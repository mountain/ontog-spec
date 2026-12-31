#!/usr/bin/env python3
"""Check the choice of rules and independent generated workloads."""
from pathlib import Path
import subprocess as sp
from tempfile import TemporaryDirectory
import sys, re, json
from audit_claims import audit, require, tokens
from recheck import BASIS, BASIS_SHA, PY_SHA, CLAIMS, digest, python_labels, rust_stats
ref=Path(sys.argv[1]).resolve()
mm=ref/'ontog/research/m07/target'
py=ref/'proof-scaffold/mmverify.py'
require(digest(BASIS)==BASIS_SHA and digest(py)==PY_SHA,"unrecognized verifier or basis")
bin=Path('target/release/ontog-form')
def run_check(label,path,args):
    db=out/(label+'.mm')
    with db.open('wb') as sink:
        c=sp.run([bin,*args,'prove',path],check=True,stdout=sink,stderr=sp.PIPE,text=True)
    print(label,c.stderr.strip())
    audit(path,db,BASIS)
    text=list(tokens(db.read_bytes()))
    expected=[text[i-1] for i,t in enumerate(text) if t=='$p']
    result=sp.run([mm/'release/examples/stream',mm/'deployment',db],capture_output=True,text=True)
    r=rust_stats(result)
    verified=python_labels(sp.run([sys.executable,'-B',py,db],capture_output=True,text=True))
    require(verified==expected and r['theorems']==len(expected),"missing theorems")
    print(f"Both verified {r['theorems']} proofs, {r['steps']} M0.7 steps.")
def statements(name,rows):
    path=out/(name+'.ontog')
    header='{name:claim}｜{form:left}｜{form:right}'
    doc='claims.relation {\n    '+header+'\n'
    for row in rows:doc+='\n    '+'\n    '.join(row)+'\n'
    path.write_text(doc+'}\n')
    return path
with TemporaryDirectory(dir="target") as tmp:
    out=Path(tmp)
    profile=Path("profile/form.ontog").read_text()
    plain=out/'cases.ontog'
    plain.write_text(profile.replace('reductions.relation','without-shortcuts.relation',1))
    run_check("no-shortcuts",CLAIMS,["--schema",plain])
    rows=[]
    closed=[[""]]
    for n in range(1,6):
        closed.append(['('+a+')'+b for i in range(n) for a in closed[i] for b in closed[n-1-i]])
    for i,x in enumerate(t for group in closed for t in group):
        z=x
        while len(z)>2:
            prev=z
            z=z.replace('()()','()').replace('(())','')
            require(prev!=z,'no reduction')
        rows.append((f'closed-{i}',x or 'ε',z or 'ε'))
    require(len(rows)==65,'expected all closed forms up to size five')
    run_check("arithmetic",statements("arithmetic",rows),[])
    for k in [2,4,6]:
        t=['('+chr(97+i)+chr(97+i+k)+')' for i in range(k)]
        run_check(f'pairs{k}',statements('pairs',[('requested',''.join(t),''.join(reversed(t)))]),[])
    for l,r in [('a','(a)'),('a','ab'),('(ab(ab)c)','()')]:
        bad=sp.run([bin,'equal',l,r],capture_output=True,text=True)
        require(bad.returncode==1 and not bad.stdout and 'counterexample' in bad.stderr,'expected counterexample only')
        print(l,r,bad.stderr.strip())
