#!/usr/bin/env python3
"""Local, single-writer CA publication. Standard Python 3.10+, Unix."""
import argparse
from collections import deque
from contextlib import ExitStack, contextmanager
import fcntl
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import mmap
from pathlib import Path
import struct
import sys
from tempfile import mkdtemp
from threading import Condition, Thread
import time

from cells import World, Publication, HERE
from tables import read_tables

CATALOG = read_tables(HERE / "broadcast.ontog")
PROFILE = CATALOG["broadcast.schema"].one()
PORTS = frozenset(CATALOG[PROFILE["observers"]].rows)
SUPPORTED = {("console","text","each"), ("state.map","json","double-buffer"),
             ("latest.json","json","replace"), ("/latest.json","json","latest"),
             ("/events","json","replay"), ("/","html","observe")}
SIZE = 65536
LENGTH = struct.Struct("!I")


@contextmanager
def locked(f, exclusive):
    fcntl.flock(f, fcntl.LOCK_EX if exclusive else fcntl.LOCK_SH)
    try:
        yield
    finally:
        fcntl.flock(f, fcntl.LOCK_UN)


def write_map(f, mem, payload):
    if len(payload) > SIZE - LENGTH.size:
        raise ValueError("frame exceeds mapped slot")
    with locked(f, True):
        slot = 1 - mem[0]
        start = 1 + slot * SIZE
        buf = LENGTH.pack(len(payload)) + payload
        mem[start:start+len(buf)] = buf
        mem[0] = slot


def read_map(path):
    with path.open("rb") as f, locked(f, False), mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as mem:
        if len(mem) != 1 + SIZE*2 or mem[0] > 1:
            raise ValueError("bad map")
        start = 1 + mem[0]*SIZE
        n, = LENGTH.unpack_from(mem, start)
        if not 0 < n <= SIZE - LENGTH.size:
            raise ValueError("missing frame")
        return mem[start+4:start+4+n]


class History:
    """Only immutable frames under the lock. Client writes always happen outside."""
    def __init__(self, capacity):
        self.cv = Condition()
        self.frames = deque(maxlen=capacity)
        self.closed = False

    def push(self, version, data):
        with self.cv:
            self.frames.append((version, data))
            self.cv.notify_all()

    def next(self, last):
        with self.cv:
            self.cv.wait_for(lambda: self.closed or (self.frames and self.frames[-1][0] != last))
            if self.closed:
                return None
            version, data = self.frames[-1]
            if last is None:
                return "frame", version, data
            if self.frames[0][0] <= last + 1 <= version:
                return "frame", *self.frames[last + 1 - self.frames[0][0]]
            return "reset", version, data

    def close(self):
        with self.cv:
            self.closed = True
            self.cv.notify_all()


def frames(world, period):
    """Compile a single closed cycle before touching any output."""
    transitions = CATALOG[PROFILE["loop"]]
    state = PROFILE["start"]
    order = []
    for _ in transitions.rows:
        row = transitions.one(**{"from": state})
        state = row["to"]
        order.append(row["perform"])
        if state == PROFILE["start"]:
            break
    if (state != PROFILE["start"] or sorted(order) != ["advance", "publish", "wait"]
            or order[0] != "publish" or len(order) != len(transitions.rows)):
        raise ValueError("need a closed cycle with one publication, wait and advance")
    current = Publication(world.seed)
    while True:
        for action in order:
            if action == "publish":
                yield current.current
            elif action == "wait":
                time.sleep(period)
            elif action == "advance":
                world.advance(current)


def handler(history, program):
    source = json.dumps(program, ensure_ascii=False).replace("<", r"\u003c")
    page = (HERE / "life.html").read_text(encoding="utf-8")
    left, _, rest = page.partition('<script type="application/json" id="module">')
    page = (left + '<script type="application/json" id="module">\n' + source +
            '\n</script>' + rest.partition("</script>")[2]).encode()

    class Feed(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_GET(self):
            self.connection.settimeout(5)
            path = self.path.split("?", 1)[0]
            route = next((r[2] for r in PORTS if r[0] == path and path.startswith("/")), None)
            try:
                if route == "replay":
                    self.stream()
                    return
                if route == "observe":
                    body, mime = page, "text/html; charset=utf-8"
                elif route == "latest":
                    current = history.next(None)
                    if current is None:
                        return
                    body, mime = current[2], "application/json"
                else:
                    self.send_error(404)
                    return
                self.send_response(200)
                self.send_header("Content-Type", mime)
                self.send_header("Cache-Control", "no-store")
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)
            except (ConnectionError, TimeoutError):
                pass

        def stream(self):
            last = self.headers.get("Last-Event-ID")
            if last is not None:
                if not last.isdecimal() or len(last) > 19:
                    self.send_error(400)
                    return
                last = int(last)
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.send_header("Cache-Control", "no-cache")
            self.end_headers()
            while item := history.next(last):
                event, last, body = item
                self.wfile.write(f"id: {last}\nevent: {event}\ndata: ".encode() + body + b"\n\n")
    return Feed


def broadcast(args):
    if not PORTS <= SUPPORTED or not 0.001 <= args.interval <= 3600 or not 0 <= args.port <= 65535:
        raise ValueError("unsupported output or invalid arguments")
    if args.steps is not None and args.steps < 0:
        raise ValueError("negative step count")
    world = World(HERE / PROFILE["program"])
    clock = frames(world, args.interval)
    initial = next(clock)
    history = History(int(PROFILE["history"]))
    if not history.frames.maxlen:
        raise ValueError("empty history")
    out = args.out
    if out:
        out.mkdir(parents=True, exist_ok=False)
    else:
        out = Path(mkdtemp(prefix="ontog-"))
    ports = {row[0] for row in PORTS}
    with ThreadingHTTPServer(("127.0.0.1", args.port), handler(history, world.source)) as http, ExitStack() as stack:
        if "state.map" in ports:
            f = stack.enter_context((out / "state.map").open("x+b"))
            f.truncate(1 + 2*SIZE)
            mem = stack.enter_context(mmap.mmap(f.fileno(), 0))

        def emit(frame):
            rows, g = frame.value, frame.version
            body = json.dumps({"generation": g, "rows": rows,
                               "live": sum(row.count(world.counted) for row in rows)},
                              ensure_ascii=False, separators=(",", ":")).encode()
            if "state.map" in ports:
                write_map(f, mem, body)
            if "latest.json" in ports:
                temp = out / ".next"
                temp.write_bytes(body)
                temp.replace(out / "latest.json")
            history.push(g, body)
            if "console" in ports:
                print("g" + str(g), "/".join(rows), flush=True)

        frame = initial
        emit(frame)
        server = Thread(target=http.serve_forever, kwargs={"poll_interval": .05}, daemon=True)
        server.start()
        print(json.dumps({"url": f"http://127.0.0.1:{http.server_port}",
                          "out": str(out.resolve())}), file=sys.stderr, flush=True)
        try:
            while args.steps is None or frame.version < args.steps:
                frame = next(clock)
                emit(frame)
        finally:
            history.close()
            http.shutdown()
            server.join()


if __name__ == "__main__":
    cli = argparse.ArgumentParser()
    cli.add_argument("--port", type=int, default=0)
    cli.add_argument("--out", type=Path, help="new directory, must not exist")
    cli.add_argument("--interval", type=float, default=int(PROFILE["period"])/1000)
    cli.add_argument("--steps", type=int, help="number of updates after g0, default continuous")
    cli.add_argument("--read", type=Path, help="read one mapped snapshot and exit")
    args = cli.parse_args()
    try:
        if args.read:
            print(read_map(args.read).decode())
        else:
            broadcast(args)
    except KeyboardInterrupt:
        pass
    except (OSError, ValueError) as exc:
        cli.error(str(exc))
