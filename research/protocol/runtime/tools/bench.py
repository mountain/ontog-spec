"""Compare direct Schema::convert and the standalone execute library in fresh
Linux processes, alternating order on one pinned CPU. Input is already resident.
Setup = Schema::builtin, first = first operation, warm = median of up to 127
further calls or 0.5 ms of timed work per process. Report medians of process
times and maximum process VmHWM, including input, setup and one output, before
post-run validation. Excludes CLI dispatch, file I/O, certification, result drop
and process startup. Repeat the source records to increase the list size.
"""
import argparse
import hashlib
import json
import os
import platform
import statistics
import subprocess
import tempfile
from pathlib import Path

root = Path(__file__).resolve().parents[1]
r0 = root.parents[1]/"r0"
exe = root/"target/release/examples/bench"
fields = ("resident_kib setup_ns setup_kib first_ns first_kib warm_ns calls "
          "peak_kib output_bytes").split()


def digest(data):
    return hashlib.sha256(data).hexdigest()


def summary(values):
    items = [dict(zip(fields, a, strict=True)) for a in values]
    result = {"runs": values}
    for key in fields:
        f = max if key.endswith("_kib") else statistics.median
        result[key] = f(i[key] for i in items)
    return result


def bench(args):
    os.sched_setaffinity(0, {args.cpu})
    report = dict(method=__doc__, cpu=args.cpu, arch=platform.machine(),
                  rustc=subprocess.check_output(["rustc", "-V"], text=True).strip(),
                  trials=args.trials, worker_sha256=digest(exe.read_bytes()),
                  fields=fields, examples={})
    print("case / input B | R0 then runtime: setup us, first us, warm us, peak MiB")
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp)/"input"

        def case(name, form, raw, workload):
            path.write_bytes(raw)
            runs = {"r0": [], "runtime": []}
            for trial in range(args.trials):
                for mode in (list(runs)[::(-1 if trial % 2 else 1)]):
                    line = subprocess.check_output([exe,mode,form,path,workload],
                                                   timeout=90)
                    runs[mode].append([int(x) for x in line.split()])
            out = {k: summary(v) for k, v in runs.items()}
            assert out["runtime"]["output_bytes"] == out["r0"]["output_bytes"]
            report["examples"][name] = dict(form=form, workload=workload,
                 input_bytes=len(raw), input_sha256=digest(raw), **out)
            print(f"{name} / {len(raw)}", *(f"| {r['setup_ns']/1e3:.2f}, "
                  f"{r['first_ns']/1e3:.2f}, {r['warm_ns']/1e3:.3f}, "
                  f"{r['peak_kib']/1024:.2f}" for r in out.values()), flush=True)

        raw = (r0/"examples/variants.csv").read_bytes()
        for mode in ["restore", "canonical"]:
            case("variants-"+mode, "weather-csv", raw, mode)
        for name, form in [("places", "places-csv"), ("weather", "weather-csv")]:
            src = r0/f"examples/{name}.csv"
            data = src.read_bytes()
            for times in (1, 10_000):
                case(f"{name}-{len(data.splitlines())*times}", form,
                     data*times, "canonical")
        for form in ("brief-zh", "brief-en"):
            raw = subprocess.check_output([exe,"brief",form,r0/"examples/weather.csv"])
            case(form, form, raw, "restore")
        case("source", "source", args.source.read_bytes(), "restore")
    with args.output.open("x") as f:
        json.dump(report, f, ensure_ascii=False, separators=(",",":"))
        f.write("\n")


if __name__ == "__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("output", type=Path)
    p.add_argument("--source", type=Path, default=r0/"profile/io.ontog")
    p.add_argument("--cpu", type=int, default=min(os.sched_getaffinity(0)))
    p.add_argument("--trials", type=int, default=7)
    a=p.parse_args()
    if a.trials < 1 or a.output.exists():
        p.error("choose a positive trial count and fresh output path")
    bench(a)
