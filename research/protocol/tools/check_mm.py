#!/usr/bin/env python3
"""P0 differential replay and process measurements for an uncompressed database.

Run separately from the P0 policy audit. Verifiers accept derivations relative
to *whatever* axioms they are given. They do not certify the export policy.

  python3 -B tools/check_mm.py ../../../form-ref target/issued/protocol.mm \
      target/verify.json --trials 9 --cpu 1

Linux, cc, Python 3.11+, staged OntoG M0.7 and unmodified ProofScaffold.
"""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys
import tempfile

PY_SHA = "65c0e68edf5d5c46043599c0794be44a48f7143dff9da82f05e4cabe6ede93e5"

# As in F0, fork from a small monitor so Linux does not charge the Python
# driver's pre-exec resident pages to the verifier's peak in wait4.
MONITOR = r"""
#define _GNU_SOURCE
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


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def tokens(raw):
    comment = False
    for word in raw.decode("ascii").split():
        if word == "$(":
            require(not comment, "nested comment")
            comment = True
        elif word == "$)":
            require(comment, "stray comment closer")
            comment = False
        elif not comment:
            yield word
    require(not comment, "unfinished comment")


def inventory(raw):
    """Count labels, direct edges and $e comparisons without evaluating terms.

    For each explicit proof, count one final comparison plus each active
    essential hypothesis of every applied assertion. This checks the M0.7
    statistics independently, including applications of local helpers.
    """
    stream = tokens(raw)
    active = [0]
    assertions = {}
    proof_rows = []
    total = dict(axioms=0, theorems=0, steps=0, checks=0, dependencies=0, saves=0, reads=0)
    for key in stream:
        if key == "${":
            active.append(active[-1])
            continue
        if key == "$}":
            require(len(active) > 1, "stray scope end")
            active.pop()
            continue
        kind = key if key in ("$c", "$v", "$d") else next(stream, None)
        require(kind in ("$c", "$v", "$d", "$e", "$f", "$a", "$p"), f"unexpected {key}")
        steps = None
        for token in stream:
            if token == "$.":
                break
            if token == "$=":
                require(kind == "$p" and steps is None, f"unexpected proof at {key}")
                steps = []
            elif steps is not None:
                steps.append(token)
        else:
            raise ValueError(f"unfinished {key}")
        if kind == "$e":
            active[-1] += 1
        if kind == "$p":
            require(steps and steps[0] != "(", f"expected explicit proof for {key}")
            deps = list(dict.fromkeys(t for t in steps if t in assertions))
            proof_rows.append((key, len(steps), deps))
            total["theorems"] += 1
            total["steps"] += len(steps)
            total["checks"] += 1 + sum(assertions.get(t, 0) for t in steps)
            total["dependencies"] += len(deps)
        if kind in ("$a", "$p"):
            require(key not in assertions, f"duplicate assertion {key}")
            assertions[key] = active[-1]
            total["axioms"] += kind == "$a"
    require(len(active) == 1 and proof_rows, "unclosed scope or no proofs")
    return proof_rows, total


def run(cmd):
    return subprocess.run(cmd, stdin=subprocess.DEVNULL, capture_output=True,
                          text=True, timeout=180)


def success(cmd):
    proc = run(cmd)
    require(proc.returncode == 0, f"verifier exited {proc.returncode}: {proc.stderr[-600:]}")
    return proc


def counters(proc, expected):
    stats = json.loads(proc.stdout)
    for key, value in expected.items():
        require(stats.get(key) == value, f"M0.7 {key} != independent count {value}")
    timings = {k: stats.pop(k) for k in ("verify_ns", "setup_ns")}
    stats.pop("audit_ns", None)
    return stats, timings


def check_python(proc, labels):
    actual = re.findall(r"^verifying (\S+)$", proc.stderr, re.MULTILINE)
    require(actual == labels, "ProofScaffold theorem labels or order changed")


def replay(cmd, db, work, rows, expected, fixed):
    first, second = work / "trace.tsv", work / "replay.tsv"
    for mode, target in [("trace", first), ("audit", second)]:
        stats, _ = counters(success([*cmd, db, mode, target]), expected)
        require(stats == fixed, f"M0.7 {mode} totals changed")
    require(first.read_bytes() == second.read_bytes(), "M0.7 trace and replay differ")
    lines = first.read_text("ascii").splitlines()
    require(len(lines) == len(rows), "incorrect trace length")
    for line, (name, count, deps) in zip(lines, rows):
        require(line.split("\t") == [name, str(count), "0", "0", " ".join(deps)],
                f"M0.7 label, steps or direct dependencies differ at {name}")
    return digest(first)


def negative(raw, commands, work):
    # One theorem retains its correct claim, the other retains its proof.
    tests = [
        ("missing-reflect-step", b"reflect $p eq cross cross a a $= va ",
         b"reflect $p eq cross cross a a $= ", "reflect: stack underflow", "stack underflow"),
        ("changed-cases-target", b"cases $p eq a b $= ", b"cases $p eq a blank $= ",
         "cases: claim-mismatch", "assertion proved doesn't match"),
    ]
    # Flip proven counterexamples to positive claims, keeping the proof.
    for name, kind, contrast, claim in [
        ("spelling", b"papart", b"papart", b"peq"),
        ("mass", b"qmass qdifferent", b"qdifferent", b"qsame"),
        ("trace", b"qtrace qdifferent", b"qdifferent", b"qsame"),
    ]:
        match = re.search(rb"^(o[0-9]+) [$]p " + kind + b" ", raw, re.M)
        if match:
            label = match[1].decode("ascii")
            tests.append((name + "-false-equality", match[0], match[0].replace(contrast, claim),
                          label + ": claim-mismatch", "assertion proved doesn't match"))
    records = {}
    for name, before, after, m07, py in tests:
        require(raw.count(before) == 1, f"cannot locate unique control site for {name}")
        path = work / (name + ".mm")
        path.write_bytes(raw.replace(before, after, 1))
        records[name] = {}
        for tool, reason in [("m07", m07), ("proofscaffold", py)]:
            result = run([*commands[tool], path])
            require(result.returncode == 1 and reason in result.stderr,
                    f"{tool} unexpected control outcome for {name}: {result.stderr[-500:]}")
            records[name][tool] = result.stderr.strip().splitlines()[-1]
    return records


def benchmark(commands, db, work, count, labels, expected):
    observer = work / "observe"
    subprocess.run(["cc", "-std=c11", "-O2", "-x", "c", "-", "-o", observer],
                   input=MONITOR, text=True, check=True, timeout=60)
    runs = {name: [] for name in commands}
    fixed = None
    for i in range(count + 1):
        order = list(commands)
        if i % 2:
            order.reverse()
        for name in order:
            path = work / f"{name}-{i}"
            proc = success([observer, path, *commands[name], db])
            wall, rss = map(int, path.read_text().split())
            row = {"wall_ns": wall, "peak_kib": rss}
            if name == "m07":
                stats, times = counters(proc, expected)
                if fixed is None:
                    fixed = stats
                require(stats == fixed, "M0.7 counters changed during measurements")
                row.update(times)
            else:
                check_python(proc, labels)
            runs[name].append(row)
    summary = {}
    for name, items in runs.items():
        first, *repeat = items
        summary[name] = {
            "first_process": first,
            "median": {k: statistics.median(r[k] for r in repeat)
                       for k in first if k.endswith("_ns")},
            "peak_kib": max(r["peak_kib"] for r in repeat),
            "trials": repeat,
        }
    return summary, fixed


def verify(args, work):
    target = args.reference / "ontog/research/m07/target"
    rust = [target / "release/examples/stream", target / "deployment"]
    py = [sys.executable, "-B", args.reference / "proof-scaffold/mmverify.py"]
    require(digest(py[-1]) == PY_SHA, "unexpected ProofScaffold version")
    commands = {"m07": rust, "proofscaffold": py}
    original = args.database.read_bytes()
    # Keep both tools on exactly the same immutable input snapshot.
    db = work / "input.mm"
    db.write_bytes(original)
    db.chmod(0o444)
    rows, expected = inventory(original)
    labels = [row[0] for row in rows]
    measured, stats = benchmark(commands, db, work, args.trials, labels, expected)
    trace = replay(rust, db, work, rows, expected, stats)
    controls = negative(original, commands, work)
    require(args.database.read_bytes() == original == db.read_bytes(), "input changed")
    return dict(
        method=("One first-process observation followed by alternating, repeated fresh "
                "processes with warm file cache. No OS cache eviction. Inputs already "
                "resident. Median times and maximum wait4 peak KiB exclude the first "
                "observation. Wall includes fork, exec, setup, verification and exit with "
                "captured output. M0.7 reports setup and verification separately. "
                "Independent counting, trace, replay and negative tests are untimed."),
        cpu=args.cpu, python=sys.version.split()[0], arch=os.uname().machine,
        database_bytes=len(original), database_sha256=sha256(original).hexdigest(),
        proofscaffold_sha256=PY_SHA, m07_binary_sha256=digest(rust[0]),
        m07_trace_and_replay_sha256=trace, matched_theorems=labels,
        counters=stats, independent_counts=expected, negative_controls=controls,
        benchmarks=measured,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("reference", "database", "out"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--trials", type=int, default=9)
    parser.add_argument("--cpu", type=int, default=min(os.sched_getaffinity(0)))
    args = parser.parse_args()
    if args.trials < 1 or args.out.exists():
        parser.error("positive trial count and a new output path required")
    os.sched_setaffinity(0, {args.cpu})
    with tempfile.TemporaryDirectory(dir=args.out.parent) as tmp:
        result = verify(args, Path(tmp))
    with args.out.open("x", encoding="utf-8") as out:
        json.dump(result, out, indent=2)
        out.write("\n")
    counts = result["independent_counts"]
    print("Database SHA-256", result["database_sha256"])
    print(f"Both verifiers matched {counts['theorems']} theorem labels in order.")
    print(f"M0.7 trace and replay matched. Independently counted {counts['steps']} steps, "
          f"{counts['checks']} comparisons and {counts['dependencies']} direct edges.")
    print("Both rejected", ", ".join(result["negative_controls"]))


if __name__ == "__main__":
    main()
