#!/usr/bin/env python3
"""Black-box replay across the console, mapped bytes, JSON file, HTTP and SSE."""
import json
from pathlib import Path
import select
import signal
import subprocess
import sys
import time
from tempfile import TemporaryDirectory
import unittest
from urllib.request import build_opener, ProxyHandler, Request

LIVE = Path(__file__).resolve().with_name("live.py")
CMD = [sys.executable, "-B", str(LIVE)]
BLINKER = [
    [".....", ".....", ".OOO.", ".....", "....."],
    [".....", "..O..", "..O..", "..O..", "....."],
]


class Live(unittest.TestCase):
    def check_frame(self, frame):
        g = frame["generation"]
        self.assertIs(type(g), int)
        self.assertGreaterEqual(g, 0)
        self.assertEqual(frame["rows"], BLINKER[g % 2])
        self.assertEqual(frame["live"], 3)
        return g

    def event(self, stream, expected="frame"):
        fields = {}
        for _ in range(16):
            line = stream.readline(65536)
            self.assertTrue(line, "SSE ended before the next frame")
            if not line.strip() and fields:
                break
            if line.strip() and not line.startswith(b":"):
                key, value = line.decode().split(":", 1)
                fields[key] = value.strip()
        self.assertEqual(fields["event"], expected)
        g = self.check_frame(json.loads(fields["data"]))
        self.assertEqual(fields["id"], str(g))
        return g

    def test_slow_observer(self):
        # A connected client stops reading. Other clients still get newer generations.
        with TemporaryDirectory() as root:
            child = subprocess.Popen(CMD + ["--out", str(Path(root)/"frames"), "--interval", "0.005"],
                                     stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
            try:
                self.assertTrue(select.select([child.stderr], [], [], 6)[0])
                url = json.loads(child.stderr.readline())["url"]
                client = build_opener(ProxyHandler({}))
                with client.open(url + "/events", timeout=4) as stalled:
                    initial = self.event(stalled)
                    limit = time.monotonic() + 4
                    while time.monotonic() < limit:
                        with client.open(url + "/latest.json", timeout=2) as response:
                            now = self.check_frame(json.load(response))
                        if now >= initial + 40:
                            break
                        time.sleep(.03)
                    self.assertGreaterEqual(now, initial + 40)
                    request = Request(url+"/events", headers={"Last-Event-ID": str(initial)})
                    with client.open(request, timeout=4) as reconnect:
                        reset = self.event(reconnect, "reset")
                        self.assertGreaterEqual(reset, now)
                        self.assertEqual(self.event(reconnect), reset+1)
            finally:
                if child.poll() is None:
                    child.send_signal(signal.SIGINT)
                try:
                    child.communicate(timeout=5)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.communicate()
                    self.fail("server did not stop")

    def test_loopback(self):
        with TemporaryDirectory() as root:
            out = Path(root) / "run"
            p = subprocess.Popen(CMD + ["--port", "0", "--out", str(out), "--interval", "0.08"],
                                 stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            try:
                self.assertTrue(select.select([p.stderr], [], [], 6)[0], "no startup report")
                address = json.loads(p.stderr.readline())
                url = address["url"].rstrip("/")
                self.assertTrue(url.startswith("http://127.0.0.1:"))
                self.assertEqual(Path(address["out"]).resolve(), out.resolve())
                client = build_opener(ProxyHandler({}))
                with client.open(url + "/", timeout=5) as response:
                    self.assertIn(b"<html", response.read().lower())
                with client.open(url + "/events", timeout=5) as stream:
                    self.assertEqual(stream.headers.get_content_type(), "text/event-stream")
                    first = self.event(stream)
                    for i in range(1, 7):
                        self.assertEqual(self.event(stream), first + i)
                replay = Request(url + "/events", headers={"Last-Event-ID": str(first)})
                with client.open(replay, timeout=5) as stream:
                    self.assertEqual(self.event(stream), first + 1)
                    self.assertEqual(self.event(stream), first + 2)
                with client.open(url + "/latest.json", timeout=5) as response:
                    network = self.check_frame(json.load(response))
                disk = self.check_frame(json.loads((out / "latest.json").read_bytes()))
                raw = subprocess.check_output(CMD + ["--read", str(out / "state.map")], timeout=5)
                mapped = self.check_frame(json.loads(raw))
                self.assertGreaterEqual(min(network, disk, mapped), first + 6)
            finally:
                if p.poll() is None:
                    p.send_signal(signal.SIGINT)
                try:
                    stdout, stderr = p.communicate(timeout=5)
                except subprocess.TimeoutExpired:
                    p.kill()
                    p.communicate()
                    self.fail("live.py did not stop after SIGINT")
            self.assertEqual(p.returncode, 0, stderr.decode(errors="replace"))
            lines = stdout.decode("ascii").splitlines()
            self.assertGreater(len(lines), first + 6)
            for generation, line in enumerate(lines):
                self.assertEqual(line, f"g{generation} " + "/".join(BLINKER[generation % 2]))


if __name__ == "__main__":
    unittest.main()
