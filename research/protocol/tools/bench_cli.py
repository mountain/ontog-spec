#!/usr/bin/env python3
"""Standalone dispatch, fresh process with resident file cache. Includes fork,
exec, file access, dispatch, guards, operation, stdout, exit and wait4. First
excluded, median of repeated times and largest process peak RSS in KiB.
"""
import argparse
import json
import os
from pathlib import Path
from statistics import median
import subprocess
import tempfile

from check_mm import MONITOR, digest, require

ROOT = Path(__file__).resolve().parents[1]


def sample(binary, directory, trials):
    monitor = directory / "monitor"
    subprocess.run(["cc", "-std=c11", "-O2", "-x", "c", "-", "-o", monitor],
                   input=MONITOR.encode(), check=True)
    times = directory / "times"
    data = directory / "data"
    raw = (ROOT.parent / "r0/examples/variants.csv").read_bytes()
    tests = [
        ("as-set", b"AAB", b"AB"),
        ("balanced-draw", b"AAABBB", b"AB"),
        ("distinct-replay", b"BA", b"BA"),
        ("weather-editor", raw, raw),
        ("normalize-weather", raw, b"hangzhou,showers,14,23\nnanjing,cloudy,-3,2\n"),
    ]
    out = {}
    for entry, value, expected in tests:
        data.write_bytes(value)
        runs = []
        for _ in range(trials + 1):
            actual = subprocess.check_output([monitor, times, binary, entry, data])
            require(actual == expected, f"output changed at {entry}")
            wall, peak = map(int, times.read_text().split())
            runs.append(dict(wall_ns=wall, peak_kib=peak))
        out[entry] = dict(first_process=runs[0], trials=runs[1:],
                          wall_ns=median(r["wall_ns"] for r in runs[1:]),
                          peak_kib=max(r["peak_kib"] for r in runs[1:]))
        print(entry, out[entry]["wall_ns"], "ns", out[entry]["peak_kib"], "KiB")
    return out


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("binary", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--trials", type=int, default=9)
    p.add_argument("--cpu", type=int, default=min(os.sched_getaffinity(0)))
    a = p.parse_args()
    if a.trials < 1 or a.output.exists():
        p.error("positive trial count and a new output path required")
    os.sched_setaffinity(0, {a.cpu})
    with tempfile.TemporaryDirectory() as d:
        obj = dict(method=__doc__, cpu=a.cpu, binary_sha256=digest(a.binary),
                   benchmarks=sample(a.binary, Path(d), a.trials))
        with a.output.open("x") as f:
            json.dump(obj, f, indent=2)
            f.write("\n")
