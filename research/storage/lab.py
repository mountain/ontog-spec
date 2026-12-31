#!/usr/bin/env python3
"""0003 live replay. Linux x86-64, Python 3.10+, GCC, objdump, local TCP, ext4."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import errno
import mmap
import os
from pathlib import Path
import socket
from statistics import median
import struct
import sys
from tempfile import TemporaryDirectory
from time import perf_counter_ns

from model import DATA, IMPLEMENTATIONS, R1, Provider, join, read, require
from native import compile_kernels, edges

SIZE = 4 * 1024 * 1024
CHUNK = 64 * 1024
REPEATS = 11
PAIR = struct.Struct("!QQ")
COMMANDS = {"tcp-fetch": b"F", "tcp-scan": b"S", "tcp-reuse": b"R",
            "tcp-copy": b"E", "tcp-prefix": b"P"}
# Bind each trusted implementation to its actual form, operation and method.
BINDINGS = {"scalar": ("array", "scan"), "word": ("array", "scan"), "simd": ("array", "scan"),
            "checked-tree": ("array", "reuse"), "buffered": ("file", "fetch"),
            "direct": ("file", "fetch"), "file-copy": ("file-stream", "transfer"),
            "tcp-copy": ("tcp-stream", "transfer"), "file-prefix": ("file-stream", "pull"),
            "tcp-prefix": ("tcp-stream", "pull"), "tcp-fetch": ("remote-array", "fetch"),
            "tcp-scan": ("remote-array", "scan"), "tcp-reuse": ("remote-array", "reuse")}
LAWS = {"preserve": ("summarize-lf", "count-and-prefix"),
        "advance": ("consume-lf", "offset-and-suffix"), "deliver": ("write-read", "ordered-bytes")}


def admitted(t):
    providers = []
    for form, protocol, ask, via, name in t["trials"]:
        require(BINDINGS.get(name) == (form, via), "incompatible provider")
        law, duty = IMPLEMENTATIONS[via]
        operation, obs = LAWS[law]
        require(ask == operation and (ask, obs, law) in t[protocol], "missing protocol")
        require((law, via, duty) in t["contracts"], "missing obligation")
        scope = "cursor" if via == "pull" else "whole"
        require(("owner", ask, scope, via) in t["access"], "missing grant")
        require(name not in providers, "duplicate trial")
        providers.append(name)
    return providers


def checked_tree(blob, scan):
    """Construct the tree bottom up on a pinned immutable byte object."""
    level = []
    for a in range(0, len(blob), CHUNK):
        piece = blob[a:a + CHUNK]
        value = scan(piece)
        require(value == (piece.count(10), (piece + b"\n").index(10)), "bad leaf")
        level.append(value)
    while len(level) > 1:
        level = [join(level[i], level[i+1]) if i+1 < len(level) else level[i]
                 for i in range(0, len(level), 2)]
    root, = level

    def lookup(obj, a, b, unit, law):
        require(obj is blob and (a, b, unit, law) == (0, len(blob), "byte", "lf-v1"),
                "stale or misaligned lookup")
        return root
    return lookup


def recv_exact(sock, size):
    buf = bytearray(size)
    view = memoryview(buf)
    while view:
        n = sock.recv_into(view)
        require(n > 0, "short TCP message")
        view = view[n:]
    return buf


@contextmanager
def peer(blob, scan, reuse):
    """One established loopback TCP connection. Both endpoints agree on SIZE."""
    def serve(sock):
        with sock:
            while cmd := sock.recv(1):
                if cmd in (b"F", b"P"):
                    reply = blob
                elif cmd == b"S":
                    reply = PAIR.pack(*scan(blob))
                elif cmd == b"R":
                    reply = PAIR.pack(*reuse())
                elif cmd == b"E":
                    reply = recv_exact(sock, SIZE)
                else:
                    raise ValueError("bad operation")
                sock.sendall(reply)

    with socket.socket() as listener, ThreadPoolExecutor(max_workers=1) as pool:
        listener.bind(("127.0.0.1", 0))
        listener.listen(1)
        with socket.create_connection(listener.getsockname(), timeout=15) as client:
            server, _ = listener.accept()
            for s in (server, client):
                s.settimeout(15)
                s.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
            future = pool.submit(serve, server)
            yield client
        future.result()


def storage_read():
    with open("/proc/self/io") as f:
        return int(dict(line.split(": ") for line in f)["read_bytes"])


def measure(name, action, validate, *, sent=0, received=0, batch=1, storage=False):
    """One warmup. Outside the timer, check every sample and collect I/O counters."""
    samples, reads = [], []
    for run in range(REPEATS + 1):
        before = storage_read() if storage else 0
        start = perf_counter_ns()
        for _ in range(batch):
            result = action()
        elapsed = perf_counter_ns() - start
        delta = storage_read() - before if storage else None
        require(validate(result), "incorrect result from " + name)
        if run:
            samples.append(elapsed / batch / 1000)
            if storage:
                reads.append(delta)
    print(name, batch, *(f"{v:.3f}" for v in (min(samples), median(samples), max(samples))),
          sent, received, median(reads) if reads else "-", sep="\t", flush=True)
    return median(samples)


def write_file(path, blob):
    with path.open("wb") as out:
        for i in range(0, SIZE, CHUNK):
            require(out.write(memoryview(blob)[i:i+CHUNK]) == CHUNK, "short file write")
        out.flush()
        os.fsync(out.fileno())


def file_trial(name, folder, blob, scan, expected, reader):
    path = folder / name
    if name == "file-copy":
        def copy():
            write_file(path, blob)
            return path.read_bytes()
        measure(name, copy, lambda x: x == blob, storage=True)
        return
    write_file(path, blob)
    if name == "file-prefix":
        def prefix():
            with path.open("rb") as source:
                offset = reader.consume("owner", source).value
                return offset, source.tell(), source.read()
        measure(name, prefix, lambda r: r == (5, 6, blob[6:]), storage=True)
        return
    flags = os.O_RDONLY | (os.O_DIRECT if name == "direct" else 0)
    with mmap.mmap(-1, SIZE) as buf:
        buf[:] = bytes(SIZE)
        with os.fdopen(os.open(path, flags), "rb", buffering=0) as f:
            def fetch():
                require(os.preadv(f.fileno(), [buf], 0) == SIZE, "short file read")
                return scan(buf)
            measure(name, fetch, lambda r: r == expected and f.tell() == 0 and buf[:] == blob,
                    storage=True)

def tcp_trial(name, client, blob, scan, expected, reader):
    cmd = COMMANDS[name]

    def request():
        client.sendall(cmd)
        if name == "tcp-copy":
            client.sendall(blob)
            return recv_exact(client, SIZE)
        if name == "tcp-prefix":
            with client.makefile("rb") as stream:
                offset = reader.consume("owner", stream).value
                return offset, stream.read(SIZE - 6)
        if name == "tcp-fetch":
            raw = recv_exact(client, SIZE)
            return scan(raw), raw
        return PAIR.unpack(recv_exact(client, PAIR.size))

    def correct(result):
        if name == "tcp-copy":
            return result == blob
        if name == "tcp-prefix":
            return result == (5, blob[6:])
        if name == "tcp-fetch":
            return result == (expected, blob)
        return result == expected

    return measure(name, request, correct, sent=1 + (SIZE if cmd == b"E" else 0),
            received=PAIR.size if cmd in (b"R", b"S") else SIZE)


def choose(t, prices, role, checked, scan_enabled):
    candidates = []
    for form, _, op, via, name in t["trials"]:
        if form != "remote-array" or name not in prices:
            continue
        if (role, op, "whole", via) not in t["access"]:
            continue
        if (via == "reuse" and not checked) or (via == "scan" and not scan_enabled):
            continue
        candidates.append((prices[name], name))
    return min(candidates, default=(None, None))[1]


def main():
    t = read()
    names = admitted(t)
    reader = Provider(t)
    blob = (DATA[R1] * (SIZE // len(DATA[R1]) + 1))[:SIZE]
    expected = blob.count(10), blob.index(10)
    print("summary", expected, "size", len(blob), "repeats", REPEATS, file=sys.stderr)
    with TemporaryDirectory(dir=Path.cwd()) as tmp:
        folder = Path(tmp)
        kernels = compile_kernels(folder)
        edges(kernels)
        scan = kernels["simd"]
        print("provider\tbatch\tmin_us\tmedian_us\tmax_us\ttcp_sent\ttcp_received\tread_bytes")
        def build():
            return checked_tree(blob, scan)

        def root(lookup):
            return lookup(blob, 0, SIZE, "byte", "lf-v1")

        measure("build-and-check", build, lambda tree: root(tree) == expected)
        lookup = build()
        for altered in ((blob, 1, SIZE), (blob[:-1] + b"?", 0, SIZE)):
            try:
                lookup(*altered, "byte", "lf-v1")
            except ValueError:
                continue
            raise AssertionError("bad lookup admitted")

        def reuse():
            return root(lookup)

        def same(result):
            return result == expected

        for name in names:
            if name in kernels:
                measure(name, lambda: kernels[name](blob), same)
            elif name == "checked-tree":
                measure(name, reuse, same, batch=10000)
            elif name not in COMMANDS:
                try:
                    file_trial(name, folder, blob, scan, expected, reader)
                except OSError as e:
                    if name != "direct" or e.errno not in (errno.EINVAL, errno.EOPNOTSUPP):
                        raise
                    print("direct I/O unavailable", e, file=sys.stderr)
        if any(n in COMMANDS for n in names):
            with peer(blob, scan, reuse) as client:
                prices = {n: tcp_trial(n, client, blob, scan, expected, reader)
                          for n in names if n in COMMANDS}
                for role, checked, offer in [("owner", False, False), ("owner", False, True),
                                             ("owner", True, True), ("guest", True, True)]:
                    selected = choose(t, prices, role, checked, offer)
                    print(role, "checked", checked, "scan", offer, selected, file=sys.stderr)
                    if role == "guest":
                        require(selected is None, "guest cannot obtain both fields")
                    elif selected:
                        client.sendall(COMMANDS[selected])
                        got = (scan(recv_exact(client, SIZE)) if selected == "tcp-fetch"
                               else PAIR.unpack(recv_exact(client, PAIR.size)))
                        require(got == expected, "selected plan failed")


if __name__ == "__main__":
    main()
