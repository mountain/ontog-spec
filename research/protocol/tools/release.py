#!/usr/bin/env python3
"""Build only from freshly checked obligations in an isolated staging directory.

Assumes trusted source files and compilers and an exclusively owned output
directory. Receipts are records, never authorization inputs. Linux only.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import sys
import tempfile

from audit_policy import audit, require
from check_mm import MONITOR, digest

ROOT = Path(__file__).resolve().parents[1]
TOOLS = ROOT / "tools"
RUNTIME = ROOT / "runtime"


def checked(command, **kwargs):
    return subprocess.run(command, capture_output=True, check=True, **kwargs).stdout


def measure(work, profile, trials, cpu):
    observer = work / "observe"
    checked(["cc", "-std=c11", "-O2", "-x", "c", "-", "-o", observer],
            input=MONITOR.encode())
    measures = {}
    issued = work / "issued"
    for mode in ("inspect", "issue", "audit"):
        destination = work / "times"
        runs = []
        for trial in range(trials + 1):
            if mode == "audit":
                cmd = [sys.executable, "-B", TOOLS / "audit_policy.py", profile, issued]
            else:
                cmd = [ROOT / "target/release/ontog-protocol", mode, profile]
                if mode == "issue":
                    folder = issued if not trial else work / "proposal"
                    cmd.append(folder)
            checked([observer, destination, *cmd])
            wall, rss = map(int, destination.read_text().split())
            runs.append(dict(wall_ns=wall, peak_kib=rss))
            if mode == "issue" and trial:
                require({p.name: digest(p) for p in folder.iterdir()} ==
                        {p.name: digest(p) for p in issued.iterdir()}, "unstable proposal")
                shutil.rmtree(folder)
        measures[mode] = dict(first_process=runs[0], trials=runs[1:],
                              wall_ns=statistics.median(r["wall_ns"] for r in runs[1:]),
                              peak_kib=max(r["peak_kib"] for r in runs[1:]))
    observer.unlink()
    destination.unlink()
    report = dict(cpu=cpu, method="Fresh processes. First excluded, median wall and max wait4 "
                  "peak RSS, including file I/O and process startup. Warm file cache.",
                  benchmarks=measures)
    (work / "generation.json").write_text(json.dumps(report, indent=2) + "\n")


def release(args, work):
    profile = work / "profile.ontog"
    shutil.copyfile(args.profile, profile)
    source = digest(profile)
    # Rebuild the proposal engine against the very same runtime checkout.
    subprocess.run(["cargo", "build", "--offline", "--locked", "--release", "--bin",
                    "ontog-protocol"], cwd=ROOT, env=dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target")),
                   check=True)
    measure(work, profile, args.trials, args.cpu)
    issued = work / "issued"
    plan = audit(profile, issued)
    db = digest(issued / "protocol.mm")
    result = work / "verify.json"
    subprocess.run([sys.executable, "-B", TOOLS / "check_mm.py", args.reference.resolve(),
                    issued / "protocol.mm", result, "--cpu", str(args.cpu),
                    "--trials", str(args.trials)], check=True)
    require(db == json.loads(result.read_bytes())["database_sha256"]
            == digest(issued / "protocol.mm"), "database changed")
    require(audit(profile, issued) == plan and digest(profile) == source
            == digest(args.profile), "profile or goals changed")
    require(plan, "no entry met all requirements")
    approved = work / "approved.tsv"
    approved.write_bytes(plan.encode("ascii"))
    build = work / "build"
    env = dict(os.environ, ONTOG_PLAN=str(approved), CARGO_TARGET_DIR=str(build))
    subprocess.run(["cargo", "build", "--offline", "--locked", "--release", "--bin",
                    "ontog-run"], cwd=RUNTIME, env=env, check=True)
    binary = work / "ontog-run"
    shutil.copy2(build / "release/ontog-run", binary)
    shutil.rmtree(build)
    receipt = dict(entries=len(plan.splitlines()), profile_sha256=source, database_sha256=db,
                   plan_sha256=digest(approved), binary_sha256=digest(binary),
                   rustc=checked(["rustc", "-V"]).decode().strip())
    (work / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(f"Built {receipt['entries']} approved entries.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("reference", "profile", "out"):
        parser.add_argument(key, type=Path)
    parser.add_argument("--trials", type=int, default=1)
    parser.add_argument("--cpu", type=int, default=min(os.sched_getaffinity(0)))
    args = parser.parse_args()
    if args.trials < 1 or os.path.lexists(args.out):
        parser.error("use a positive trial count and a new output directory")
    os.sched_setaffinity(0, {args.cpu})
    with tempfile.TemporaryDirectory(dir=args.out.resolve().parent) as tmp:
        work = Path(tmp) / "release"
        work.mkdir()
        release(args, work)
        work.rename(args.out)


if __name__ == "__main__":
    main()
