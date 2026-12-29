"""Recompute segment, invocation and replay weights from prior samples. No worker execution."""
import math,re,sys,collections,statistics
from pathlib import Path
import argparse
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--repo',type=Path,default=Path('/workspace/Matcher'))
parser.add_argument('--scratch',type=Path,default=Path('/workspace/scratch'))
parser.add_argument('--runs',type=Path,default=Path(__file__).resolve().parent/'runs')
parser.add_argument('--worker',default='edges8')
x=parser.parse_args()
sys.path.insert(0,str(x.repo/'scripts/perf'))
import native_report as n
collections_of_fixtures={'novel':'continuum/unstable/novel','language':'continuum/unstable/language','natural':'rethink/mine/compounds','rules':'horizon/scope-log/ordinary'}
raw={}
norm=dict(s.split('\t',1) for s in (x.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if s)
def folded(s):return ''.join(norm.get(c,c) for c in s)
def guard_attempts(forms,docs):
    # Distinct lexical hits before query dispatch, counted guard checks, and saturation.
    if not forms:return (0,0)
    root={};matches=wide=0
    for form in forms:
        node=root
        for c in form:node=node.setdefault(c,{})
        node[None]=True
    for s in docs:
        for i,c in enumerate(s):
            if c not in root:continue
            node=root[c];j=i+1
            while node:
                if None in node:
                    matches+=1
                    wide+=int(i>0 and not s[i-1].isascii() or j<len(s) and not s[j].isascii())
                if j==len(s): break
                node=node.get(s[j]);j+=1
    return (matches,wide)
def classify(p,case):
    if case in raw: return raw[case]
    path=x.scratch/collections_of_fixtures[p]/'external'
    rules=(path/f'{case}.rules').read_text().splitlines()
    docs=(path/f'{case}.docs').read_text().splitlines()
    segs=guards=0;seen=[set(),set()]
    for i,rule in enumerate(rules):
        for term in re.split('[&~]',rule):
            segs+=1
            if '\\b' not in term:continue
            guards+=1
            for alt in re.sub(r'\{[^}]*\}$','',term).split('|'):
                if '\\b' in alt:
                    key=alt.replace('\\b','')
                    assert key
                    seen[i%2].add(folded(key) if i%2 else key)
    a,b=guard_attempts(seen[0],docs)
    c,d=guard_attempts(seen[1],(folded(s) for s in docs))
    raw[case]=(segs,guards,a+c,b+d,len(docs))
    return raw[case]
results={}
for panel in ['natural-cjk','natural-other','rules-eval','novel-s','novel-hold-s','language-s','novel-b','novel-hold-b','language-b']:
    if not (x.runs/f'{panel}-{x.worker}.done').exists():continue
    pars={};base={}
    aa=n.read(x.runs/f'{panel}-aa.tsv',plan=pars)
    rows=n.read(x.runs/f'{panel}-{x.worker}.tsv',plan=pars,baselines=base)
    noise=n.drift(aa)
    for name,r in rows.items():
        _,case,api=name.split('/')
        p=panel.split('-')[0];mode='batch' if api.startswith('batch_') else 'single'
        lg,width,kind=case.split('-',2)
        segs,guarded,hits,wide,docs=classify(p,case)
        assert name not in results
        results[name]=(r,base[name],n.direction(r,noise),mode,panel,p,width,lg,kind,segs,guarded,hits,wide,docs)
print('seg-weight = delta_cpu_per_doc * rule_segments / baseline_cpu_per_doc * rule_segments, summed before division')
print('label mode cells docs segments guarded lexical wide gCPU gWall unit uWall replay seg-weight faster slower')
def report(label,keep):
    for mode in ['single','batch']:
        d={k:v for k,v in results.items() if v[3]==mode and keep(v)}
        if not d:continue
        rows={k:v[0] for k,v in d.items()};base={k:v[1] for k,v in d.items()}
        flags=collections.Counter(v[2] for v in d.values())
        fns={k.split('/')[1] for k in d};s,g,h,w,t=map(sum,zip(*(raw[k] for k in fns)))
        _,_,cpu,wall,*_=n.summarize(rows,(0,0))
        u,v,*_=n.cost_mix(rows,base,replay=False)
        replay=n.cost_mix(rows,base,replay=True)[0]
        seg=n.cost_mix(rows,{k:(size,(a*d[k][9],b*d[k][9])) for k,(size,(a,b)) in base.items()},replay=False)[0]
        print(label,mode,len(d),t,s,g,h,w,*(f'{z*100:+.2f}' for z in [cpu,wall,u,v,replay,seg]),flags[-1],flags[1])
report('all',lambda v:True)
for index in (4,6):
    for k in sorted({v[index] for v in results.values()}):report(k,lambda v:v[index]==k)
report('without-natural',lambda v:v[5]!='natural')
report('matched-modes',lambda v:v[5] in ('language','novel'))
report('no-guards',lambda v:v[10]==0)
report('no-lexical-hits',lambda v:v[10]>0 and v[11]==0)
report('ascii-context',lambda v:v[11]>0 and v[12]==0)
report('wide-context',lambda v:v[12]>0)
report('natural-head',lambda v:v[5]=='natural' and v[8].startswith('head'))
report('natural-tail',lambda v:v[5]=='natural' and v[8].startswith('tail'))
report('natural-tail128',lambda v:v[5]=='natural' and v[8]=='tail128')
report('natural-tail128-up',lambda v:v[5]=='natural' and v[7] in ('ar','he') and v[8]=='tail128')
for lg in ['ar','he','hi','el','ru','zh','ja','ko']:
    report('natural-'+lg,lambda v:v[5]=='natural' and v[7]==lg)
