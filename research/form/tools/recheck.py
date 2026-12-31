#!/usr/bin/env python3
"""Recheck the F0 fixture with two unchanged verifiers and a separate claim audit.

Run on Linux with Python 3.11+, cc and the staged M0.7 deployment. Example:
  python3 -B tools/recheck.py ../../../form-ref target/form.mm target/verify.json --trials 7
All generated negative controls and the small resource observer are temporary.
"""
import argparse
import contextlib
import hashlib
import io
import json
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys
import tempfile

from audit_claims import audit, require, tokens

ROOT = Path(__file__).resolve().parents[1]
BASIS = ROOT / "proofs/basis.mm"
CLAIMS = ROOT / "profile/claims.ontog"
BASIS_SHA = "01a2b85c495c54680d2398b23b69006178736397b62f72147b09485a9c89115f"
PY_SHA = "65c0e68edf5d5c46043599c0794be44a48f7143dff9da82f05e4cabe6ede93e5"

# Calling wait4 from the Python driver directly can charge its entire
# pre-exec RSS to even the smallest child. Fork from a tiny C process.
# The timer starts just before fork. The monitor itself is never timed.
OBSERVER = r"""
#define _GNU_SOURCE
#include <stdint.h>
#include <stdio.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>
static long long ns(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) _exit(125);
    return (long long)t.tv_sec * 1000000000LL + t.tv_nsec;
}
int main(int argc, char **argv) {
    if (argc < 3) return 125;
    struct rusage usage;
    int status;
    long long start = ns();
    pid_t child = fork();
    if (child < 0) return 125;
    if (!child) {
        execv(argv[2], argv + 2);
        _exit(126);
    }
    if (wait4(child, &status, 0, &usage) != child) return 125;
    long long wall = ns() - start;
    if (!WIFEXITED(status)) return 125;
    FILE *out = fopen(argv[1], "w");
    if (!out) return 125;
    fprintf(out, "%lld %ld\n", wall, usage.ru_maxrss);
    if (fclose(out)) return 125;
    return WEXITSTATUS(status);
}
"""


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(args):
    return subprocess.run(args, capture_output=True, text=True, timeout=120,
                          stdin=subprocess.DEVNULL)


def check_claims(path):
    message = io.StringIO()
    with contextlib.redirect_stdout(message):
        audit(CLAIMS, path, BASIS)
    return message.getvalue().splitlines()


def python_labels(result):
    require(result.returncode == 0, result.stderr[-600:])
    return re.findall(r"^verifying (\S+)$", result.stderr, re.MULTILINE)


def rust_stats(result):
    require(result.returncode == 0, result.stderr[-600:])
    return json.loads(result.stdout)


def controls(db, rust, py, work):
    # The first two mutants retain every public target. The wrong guard
    # additionally has the right type and arity, but the wrong $e premise.
    text = db.read_bytes().decode("ascii")
    c1 = "c1-reflexion $p eq cross cross a a $= va "
    a1 = re.search(r"(?m)^a1 \$p (eq [^$]+)\$= [^$]+\$\.", text)
    require(a1, "missing public theorem a1")
    cases = [
        ("missing-C1-binding", c1, c1[:-3], "stack underflow", "stack underflow", ""),
        ("wrong-guard", " take-blank guard-mark ", " take-mark guard-mark ",
         "essential-mismatch", "doesn't match hypothesis", ""),
        ("wrong-C1-target", c1, c1.replace(" a a ", " a blank "),
         "claim-mismatch", "assertion proved doesn't match", "literal conclusion mismatch"),
        # Metamath accepts adding this axiom. Our external policy must refuse it.
        ("axiom-injection", a1[0], "a1 $a " + a1[1] + "$.", "", "", "unexpected $a"),
    ]
    outcomes = {}
    for name, old, new, rust_err, py_err, audit_err in cases:
        require(old in text and old != new, f"missing mutation site for {name}")
        path = work / (name + ".mm")
        path.write_bytes(text.replace(old, new, 1).encode("ascii"))
        record = {}
        for label, cmd, reason in [("m07", rust, rust_err), ("proofscaffold", py, py_err)]:
            result = run([*cmd, path])
            if reason:
                require(result.returncode == 1 and reason in result.stderr,
                        f"{name} unexpected {label} outcome: {result.stderr[-500:]}")
                record[label] = result.stderr.strip().splitlines()[-1]
            else:
                require(result.returncode == 0, f"{name} unexpected {label} rejection")
                record[label] = "accepted relative to changed axioms"
        try:
            check_claims(path)
        except ValueError as error:
            require(audit_err and audit_err in str(error), f"{name} unexpected audit rejection")
            record["audit"] = str(error)
        else:
            require(not audit_err, f"{name} passed export audit")
            record["audit"] = "unchanged claims and axioms"
        outcomes[name] = record
    return outcomes


def measure(work, count, commands, labels, fixed):
    observer = work / "observe"
    subprocess.run(["cc", "-std=c11", "-O2", "-x", "c", "-", "-o", observer],
                   input=OBSERVER, text=True, check=True, timeout=60)
    records = {k: [] for k in commands}
    for i in range(count):
        order = list(commands)
        if i % 2:
            order.reverse()
        for name in order:
            metrics = work / f"{i}-{name}"
            result = run([observer, metrics, *commands[name]])
            require(result.returncode == 0, f"{name} failed: {result.stderr[-600:]}")
            wall, rss = map(int, metrics.read_text().split())
            row = dict(wall_ns=wall, peak_kib=rss)
            if name == "m07":
                raw = rust_stats(result)
                for key in ("verify_ns", "setup_ns"):
                    row[key] = raw.pop(key)
                require(raw == fixed, "M0.7 counters changed across trials")
            else:
                require(python_labels(result) == labels, "Python theorem sequence changed")
            records[name].append(row)
    return {
        name: {
            "median": {k: statistics.median(row[k] for row in rows)
                       for k in rows[0] if k.endswith("_ns")},
            "peak_kib": max(row["peak_kib"] for row in rows),
            "trials": rows,
        } for name, rows in records.items()
    }


def verify(args, work):
    target = args.reference / "ontog/research/m07/target"
    rust = [target / "release/examples/stream", target / "deployment"]
    py = [sys.executable, "-B", args.reference / "proof-scaffold/mmverify.py"]
    require(digest(BASIS) == BASIS_SHA, "unexpected fixed theory")
    require(digest(py[-1]) == PY_SHA, "unexpected ProofScaffold version")
    db = args.database
    original = digest(db)
    messages = check_claims(db)
    words = list(tokens(db.read_bytes()))
    labels = [words[i - 1] for i, t in enumerate(words) if t == "$p"]
    require(labels, "no theorems")
    trace, replay = work / "trace.tsv", work / "replay.tsv"
    stats = rust_stats(run([*rust, db, "trace", trace]))
    for key in ("verify_ns", "setup_ns"):
        stats.pop(key)
    require(stats["theorems"] == len(labels), "wrong theorem count")
    rust_names = [row.split("\t")[0] for row in trace.read_text().splitlines()]
    require(rust_names == labels, "wrong M0.7 theorem sequence")
    rust_stats(run([*rust, db, "audit", replay]))
    require(trace.read_bytes() == replay.read_bytes(), "M0.7 replay changed proof dependencies")
    require(python_labels(run([*py, db])) == labels, "wrong Python theorem sequence")
    tests = controls(db, rust, py, work)
    benchmarks = measure(work, args.trials, {"m07": [*rust, db], "proofscaffold": [*py, db]},
                         labels, stats)
    require(digest(db) == original, "database changed")
    return dict(
        method=("Warm file cache. Separate fresh processes in alternating order. "
                "Wall includes fork, exec, setup, verification and exit with captured output. "
                "M0.7 internal timers exclude process launch. Peak KiB is the maximum "
                "wait4 ru_maxrss on Linux. Trace, replay, export audit and negative tests "
                "are separate, untimed operations."),
        cpu=args.cpu, python=sys.version.split()[0], arch=os.uname().machine,
        database_bytes=db.stat().st_size, database_sha256=original,
        basis_sha256=BASIS_SHA, claims_sha256=digest(CLAIMS), proofscaffold_sha256=PY_SHA,
        m07_binary_sha256=digest(rust[0]), m07_trace_and_replay_sha256=digest(trace),
        matched_theorems=labels, counters=stats, audit=messages, negative_controls=tests,
        benchmarks=benchmarks,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("reference", "database", "out"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--trials", type=int, default=7)
    parser.add_argument("--cpu", type=int, default=min(os.sched_getaffinity(0)))
    args = parser.parse_args()
    if args.trials < 1 or args.out.exists():
        parser.error("positive trial count and a new output file required")
    os.sched_setaffinity(0, {args.cpu})
    with tempfile.TemporaryDirectory(dir=ROOT / "target") as temp:
        result = verify(args, Path(temp))
    with args.out.open("x", encoding="utf-8") as out:
        json.dump(result, out, indent=2)
        out.write("\n")
    print(*result["audit"], sep="\n")
    print(f"Both verifiers and M0.7 replay matched {len(result['matched_theorems'])} theorem labels.")
    print("All four controls behaved as expected, including axiom injection.")
    for name, report in result["benchmarks"].items():
        print(name, report["median"], "peak KiB", report["peak_kib"])


if __name__ == "__main__":
    main()
