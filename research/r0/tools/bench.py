"""Pinned, isolated Linux benchmark. Run after building --example bench --bins.
Each trial starts a new worker. Cold startup compiles one profile. Other phases
measure warm calls, excluding I/O, profile preparation, test assertions and final
result destruction. First untimed result is held for VmHWM and VmRSS. Up to 127
calls per trial or 0.5 ms, then median over trials. Peak is maximum observed
process high-water RSS, not isolated allocator usage. Corpus timings are sums
of file medians, not service throughput. Input is already resident for first.
"""
from pathlib import Path
import argparse, os, csv, subprocess, json, sys, tempfile, statistics, platform
from hashlib import sha256

ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT.parents[1]/"lsp/tools"))
from roundtrip import files
exe=ROOT/"target/release/examples/bench"
cli=ROOT/"target/release/ontog-r0"

def measure(phase, path, a, b, n):
    trials=[]
    for _ in range(n):
        proc=subprocess.run([exe,phase,path,a,b],capture_output=True,timeout=120)
        if proc.returncode:
            raise RuntimeError(proc.stderr[:500])
        trials.append([int(x) for x in proc.stderr.split()])
    return {"ns":statistics.median(t[0] for t in trials),
            "peak":max(t[5] for t in trials), "runs":trials}

def report(root,out,n):
    paths=files(root)
    largest=max(paths,key=lambda p:p.stat().st_size)
    def phases(p,a,b,names):
        return {phase:measure(phase,p,a,b,n) for phase in names}
    data=dict(method=__doc__,cpu=next(iter(os.sched_getaffinity(0))),trials=n,
              rustc=subprocess.check_output(["rustc","-V"],text=True).strip(),
              arch=platform.machine(), worker_sha256=sha256(exe.read_bytes()).hexdigest(),
              trial_fields="ns calls rss_before_kib hwm_before_kib rss_held_kib hwm_held_kib",
              startup=measure("startup",largest,"","",n*3), examples={}, files={})
    for j,p in enumerate(paths):
        data["files"][p.relative_to(root).as_posix()]=dict(bytes=p.stat().st_size,
             **phases(p,"source","archive",["roundtrip","convert","s0"]))
        if j%40==0: print(j+1,"of",len(paths),flush=True)
    data["corpus"]={"files":len(paths),"bytes":sum(p.stat().st_size for p in paths)}
    for phase in ["roundtrip","convert","s0"]:
        vals=[v[phase] for v in data["files"].values()]
        data["corpus"][phase]=dict(sum_ns=sum(v["ns"] for v in vals),
                                   peak=max(v["peak"] for v in vals))
    with tempfile.TemporaryDirectory() as tmp:
        def add(name,raw,a,b,more=()):
            p=Path(tmp)/name
            p.write_bytes(raw)
            stages=["first","visit","read","write","roundtrip",*more]
            data["examples"][name]=dict(bytes=len(raw),**phases(p,a,b,stages))
        for name,a,b,count in [('places','places-csv','places-bin',9),('weather','weather-csv','weather-bin',4)]:
            raw=(ROOT/'examples'/f'{name}.csv').read_bytes()
            for mult in [1,100,10000]:
                add(name+"-"+str(mult*count),raw*mult,a,b,['convert'])
        for a in ('zh','en'):
            raw=subprocess.check_output([cli,'convert','weather-csv',a,ROOT/'examples/weather.csv'])
            add(a,raw,a,'weather-csv',['convert'])
        raw=(ROOT/'examples/weather.csv').read_bytes()
        for to in ('brief-zh','brief-en'):
            p=Path(tmp)/to
            p.write_bytes(raw.splitlines(keepends=True)[0])
            data["examples"][to]=dict(bytes=p.stat().st_size,**phases(p,'weather-csv',to,['project']))
            doc=subprocess.check_output([cli,'convert','weather-csv',to,p])
            add(to+"-document",doc,to,"single",["convert"])
        add("noncanonical",(ROOT/'examples/variants.csv').read_bytes(),"weather-csv","",[])
        add("unfinished",(ROOT.parents[1]/'lsp/fixtures/unfinished-table.ontog').read_bytes(),"source","archive",["convert"])
        raw=largest.read_bytes()
        add("largest",raw,"source","archive",["convert","s0"])
        bin_data=subprocess.check_output([cli,"convert","source","archive",largest])
        p=Path(tmp)/"binary"
        p.write_bytes(bin_data)
        data["examples"]["binary"]=dict(bytes=len(bin_data),**phases(p,"archive","source",["convert"]))
    out.write_text(json.dumps(data,ensure_ascii=False,separators=(',',':'))+'\n')
    print(data["corpus"])
    print('startup',data['startup']['ns'],data['startup']['peak'])
    for name,result in data["examples"].items():
        print(name,result["bytes"]," ".join(f"{k}={v['ns']/1e3:.2f}us/{v['peak']/1024:.2f}MiB"
              for k,v in result.items() if k!='bytes'))

if __name__=='__main__':
    p=argparse.ArgumentParser()
    p.add_argument("engine",type=Path)
    p.add_argument("out",type=Path)
    p.add_argument("--trials",type=int,default=5)
    p.add_argument("--cpu",type=int,default=min(os.sched_getaffinity(0)))
    a=p.parse_args()
    if a.trials<1 or a.out.exists():p.error("choose a positive trial count and a fresh output path")
    os.sched_setaffinity(0,{a.cpu})
    report(a.engine.resolve(strict=True),a.out,a.trials)
