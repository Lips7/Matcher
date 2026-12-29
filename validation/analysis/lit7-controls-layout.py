#!/usr/bin/env python3
"""Read existing paired results and ELF artifacts. No matcher or benchmark subprocesses."""
from pathlib import Path
from statistics import median
import csv, math, os, subprocess, sys
sys.dont_write_bytecode=True
sys.path.insert(0,os.environ.get('REPORT_PATH','/workspace/Matcher/scripts/perf'))
import native_report as n

bindir=Path(os.environ.get('BIN_DIR','/workspace/scratch/batchlab'))
def inspect(label,ref):
    binary=bindir/f'profile-on-{label}'
    if not binary.exists():return
    symbols=subprocess.check_output(['nm','-CS',binary],text=True).splitlines()
    hot=[line for line in symbols if ' t <matcher_rs::search::xor::Rows>::walk::<true, false, (&matcher_rs' in line]
    if len(hot)!=1:return
    start,length=[int(t,16) for t in hot[0].split()[:2]]
    header=next(l for l in subprocess.check_output(['objdump','-h',binary],text=True).splitlines() if ' .text ' in l)
    va,offset=(int(t,16) for t in header.split()[3:6:2])
    with open(binary,'rb') as f:
        f.seek(start-va+offset);fn=f.read(length)
    if label=='stack6':
        ref[:]=fn
        assert len(fn)==387 and fn[351]==0xc3
    if not ref:return
    same=next((i for i,(a,b) in enumerate(zip(fn,ref)) if a!=b),min(len(ref),len(fn)))
    print('ELF',label,hex(start),length,'byte prefix identical to stack6',same,'/352 incl ret')
    if same>=352:
        for goal in ('earliest_pattern','first_pattern'):
            sym=next(line for line in symbols if line.endswith(f' <matcher_rs::search::Index>::{goal}'))
            p,l=(int(t,16) for t in sym.split()[:2])
            calls=subprocess.check_output(['objdump','-d',f'--start-address={p}',f'--stop-address={p+l}',binary],text=True)
            found=[s.split(':')[0].strip() for s in calls.splitlines() if 'call' in s and f'{start:x} <' in s]
            print(goal,*found)
def report(root,label):
    root=Path(root)
    path=root/f'runs/core-eval-probe-{label}.tsv'
    if not path.exists():return
    plan={}
    aa=n.read(root/'runs/core-eval-probe-aa.tsv',plan=plan)
    base={}
    sample=n.read(path,plan=plan,baselines=base)
    print('PANEL',label,'CPU and wall control drift',*[round(math.expm1(v)*100,2) for v in n.drift(aa)])
    for name in ['varied/cyrillic-literal-2048','varied-holdout/cyrillic-literal-2048','decisions/covered','decisions/covered-small','decisions/independent-delete','varied/ascii-literal-2048','varied-holdout/ascii-literal-2048']:
        for goal in ['find','is_match']:
            k=f'{name}/{goal}'
            pairs=sample[k]
            base_ns=base[k][1][0]/base[k][0]
            cpu,wall=map(median,zip(*pairs))
            print(label,k,f'{base_ns:.2f} ns {math.expm1(cpu):+.1%} cpu {math.expm1(wall):+.1%} wall {n.direction(pairs,n.drift(aa)):+} CPU pairs',*(f'{math.expm1(c):+.1%}' for c,_ in pairs))
    for group,pred in [('other91',lambda k:'cyrillic-literal-2048' not in k and 'decisions/covered/' not in k and not ('-literal-' in k and 'varied' in k and ('ascii' in k or '-32/' in k))),('other101',lambda k:'cyrillic-literal-2048' not in k and 'decisions/covered/' not in k),('all',lambda k:True)]:
        s={k:v for k,v in sample.items() if pred(k)}
        print('subset',group,n.summarize(s,n.drift(aa)),n.cost_mix(s,base,replay=False))
for root,label in [('lighter','lit7'),('phase','combined7'),('lighter','late7')]:
    report(root,label)
ref=bytearray()
for label in ('stack6','lit7','combined7','late7','scope7','gate7','bitmap7','triples7','links7')+tuple(sys.argv[1:]):
    inspect(label,ref)
