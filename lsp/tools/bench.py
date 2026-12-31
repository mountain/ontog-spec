"""S0 microbenchmarks on one Linux CPU. From lsp/ first run
cargo build --release --locked --example bench
python3 -B tools/bench.py /path/to/ontog reports/s0-bench.json --git --cpu 1
Omit --git for an extracted source directory. --smoke runs a small subset.

A fresh worker measures each stage of each file in each trial. The profile
probe measures the first builtin() call. Other phases load the profile and
input before the clock. Render/export also parse before the clock. Restore
receives only the current archive in another process. Its producer exits
before it starts. Every timed render and restore worker's last result must
match the original bytes. No source, archive or output I/O is timed.

For each warm phase, one untimed warmup, then median call latency over up to
127 calls or 0.5 ms of measured work, whichever comes first. Drop each result
outside the clock. File timings are medians across trial processes. Process
memory is sampled before and while holding the first result, before timing
repetitions or writing output. VmHWM includes setup and retained inputs.
HWM growth is only new high-water growth, not isolated heap use. RSS changes
are not allocation counts. Corpus sums exclude profile loading, process costs,
synthetic probes and the other stages. They are not end-to-end latencies.
"""
import argparse
from collections import defaultdict
import hashlib
from itertools import permutations
import json
from math import ceil
import os
from pathlib import Path
from statistics import median
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
FIELDS = ("ns", "calls", "rss_before_kib", "hwm_before_kib", "rss_held_kib", "peak_kib")
# Rotate groups to avoid a fixed slot. Restore always consumes a fresh export.
ORDERS = list(permutations(("parse", "render", "export")))
FIXTURES = ("recovery", "unfinished-call", "unfinished-table", "unclosed-block")


def sources(root, git):
    if git:
        raw = subprocess.check_output(["git", "-C", root, "ls-files", "-z", "--", "*.ontog"])
        paths = [root/os.fsdecode(p) for p in raw.split(b"\0") if p]
    else:
        paths = []
        for base, dirs, files in os.walk(root):
            dirs[:] = [d for d in dirs if d not in {"target", ".git"}]
            paths.extend(Path(base)/f for f in files if f.endswith(".ontog"))
    if not paths or any(p.is_symlink() or not p.is_file() for p in paths):
        raise ValueError("expected a nonempty corpus of regular .ontog files")
    return sorted(paths)


def prefixes(world):
    # Prefixes of complete records, preserving the original header and closing brace.
    head = b"divisibility.relation {\n"
    _, found, tail = world.partition(head)
    if not found:
        return
    body, close, _ = tail.partition(b"\n}\n")
    if not close:
        return
    header, *rows = body.split(b"\n\n")
    for n in (64, 512, 4096, 32768, len(rows)):
        if n <= len(rows):
            yield f"divisibility-{n}", head + b"\n\n".join([header, *rows[:n]]) + close


def run(exe, stage, path=None, sink=subprocess.PIPE):
    cmd = [exe, stage] + ([path] if path else [])
    child = subprocess.run(cmd, stdout=sink, stderr=subprocess.PIPE)
    if child.returncode:
        raise RuntimeError(f"{stage} {path}: {child.stderr[:700]!r}")
    row = list(map(int, child.stderr.split()))
    if len(row) != len(FIELDS):
        raise ValueError(f"invalid sample {row}")
    return row, child.stdout


def summary(rows):
    values = dict(zip(FIELDS, map(median, zip(*rows)), strict=True))
    values["hwm_growth_kib"] = median(r[5]-r[3] for r in rows)
    return dict(median=values, samples=rows)


def measure(exe, path, trials, temp):
    raw = path.read_bytes()
    samples = defaultdict(list)
    sizes = set()
    archive = temp/"current.ontog"
    for i in range(trials):
        for stage in ORDERS[i % len(ORDERS)]:
            if stage == "export":
                with archive.open("xb") as f:
                    row, _ = run(exe, stage, path, f)
                    sizes.add(f.tell())
                samples[stage].append(row)
                stage = "restore"
                row, output = run(exe, stage, archive)
                archive.unlink()
            else:
                row, output = run(exe, stage, path)
            samples[stage].append(row)
            if stage != "parse" and raw != output:
                raise ValueError(f"{stage} changed {path}")
    if len(sizes) != 1:
        raise ValueError(f"unstable export length for {path}")
    return dict(bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest(), archive_bytes=sizes.pop(),
                phases={s:summary(data) for s,data in samples.items()})


def totals(files):
    stages = {}
    for phase in ("parse", "render", "export", "restore"):
        rows = [item["phases"][phase] for item in files.values()]
        latencies = sorted(r["median"]["ns"] for r in rows)
        stages[phase] = dict(sum_file_medians_ns=sum(latencies), median_file_ns=median(latencies),
                             p95_file_ns=latencies[ceil(len(rows)*0.95)-1],
                             largest_peak_kib=max(s[5] for r in rows for s in r["samples"]))
    return dict(count=len(files), bytes=sum(f["bytes"] for f in files.values()),
                archive_bytes=sum(f["archive_bytes"] for f in files.values()), phases=stages)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("corpus", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--git", action="store_true", help="only files from git ls-files")
    p.add_argument("--cpu", type=int, default=min(os.sched_getaffinity(0)))
    p.add_argument("--trials", type=int, default=5)
    p.add_argument("--smoke", action="store_true")
    p.add_argument("--exe", type=Path, default=ROOT/"target/release/examples/bench")
    args = p.parse_args()
    if args.output.exists() or args.trials < 1:
        p.error("choose a fresh report path and a positive trial count")
    exe = args.exe.resolve(strict=True)
    root = args.corpus.resolve(strict=True)
    paths = sources(root, args.git)
    if args.smoke:
        paths = [f for f in paths if f.name in ("weather.ontog", "geometry.ontog")] or paths[:1]
        args.trials = 1
    os.sched_setaffinity(0, {args.cpu})
    files, probes = {}, {}
    largest = max(paths, key=lambda f:f.stat().st_size)
    report = dict(method=__doc__, trials=args.trials, cpu=args.cpu, source="git" if args.git else "scan",
                  smoke=args.smoke, sample_fields=FIELDS, groups=ORDERS,
                  largest=largest.relative_to(root).as_posix(),
                  rustc=subprocess.check_output(["rustc", "-V"], text=True).strip(),
                  binary_sha256=hashlib.sha256(exe.read_bytes()).hexdigest(),
                  profile=summary([run(exe, "profile")[0] for _ in range(3*args.trials)]),
                  files=files, probes=probes)
    if args.git:
        report["source_revision"] = subprocess.check_output(
            ["git", "-C", root, "rev-parse", "HEAD"], text=True).strip()
    with tempfile.TemporaryDirectory() as folder:
        temp = Path(folder)
        for i,path in enumerate(paths,1):
            key = path.relative_to(root).as_posix()
            if i % 20 == 0 or path == largest or i == len(paths):
                print(f"{i}/{len(paths)} {key}", flush=True)
            files[key] = measure(exe, path, args.trials, temp)
        extras = {name: (ROOT/"fixtures"/(name+".ontog")).read_bytes() for name in FIXTURES}
        extras["partial-utf8"] = "report.article {\n    {text:zh}\n\n    杭州今天有雨".encode()[:-1]
        if not args.smoke:
            extras.update(prefixes(largest.read_bytes()))
        for name,data in extras.items():
            path = temp/(name+".ontog")
            path.write_bytes(data)
            print(name, len(data), flush=True)
            probes[name] = measure(exe, path, args.trials, temp)
    report["corpus"] = totals(files)
    print(report["corpus"])
    with args.output.open("x", encoding="utf-8") as out:
        json.dump(report, out, ensure_ascii=False, separators=(",", ":"))
        out.write("\n")


if __name__ == "__main__":
    main()
