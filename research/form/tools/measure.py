#!/usr/bin/env python3
"""Pin each phase, measure in fresh processes, store the complete observations."""
import argparse, json, os, subprocess, statistics
from pathlib import Path
p=argparse.ArgumentParser(description=__doc__)
p.add_argument("output",type=Path)
p.add_argument("--trials",type=int,default=9)
p.add_argument("--cpu",type=int,default=min(os.sched_getaffinity(0)))
a=p.parse_args()
if a.trials<1 or a.output.exists(): p.error("choose a positive trial count and a fresh path")
os.sched_setaffinity(0,{a.cpu})
out=dict(cpu=a.cpu,trials=a.trials,rustc=subprocess.check_output(["rustc","-V"],text=True).strip(),
         fields="median_ns calls rss_before_kib hwm_before_kib rss_held_kib hwm_held_kib",phases={})
for phase in ["setup","closed","parse-closed","select","early","arith","all","cases","c9","inactive","false","pairs2","pairs4","pairs6","membership","ticket"]:
    runs=[]
    for i in range(a.trials):
        r=subprocess.run(["target/release/examples/measure",phase],text=True,capture_output=True,timeout=60)
        if r.returncode: raise ValueError(r.stderr)
        raw=list(map(int,r.stderr.split()))
        assert len(raw)==6
        runs.append(raw)
        if i==0: workload=r.stdout.strip()
        assert workload==r.stdout.strip()
    elapsed=statistics.median(x[0] for x in runs)
    peak=max(x[-1] for x in runs)
    out["phases"][phase]=dict(ns=elapsed,peak_kib=peak,workload=workload,runs=runs)
    print(f"{phase:14s} {elapsed/1000:10.3f} us {peak/1024:6.2f} MiB {workload}".rstrip(),flush=True)
a.output.write_text(json.dumps(out,indent=2)+"\n")
