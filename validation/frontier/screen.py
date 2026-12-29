from collections import defaultdict, Counter
from pathlib import Path
import csv, re, statistics
base=Path('/workspace/scratch')
mapping=dict(s.split('\t',1) for s in Path('/workspace/Matcher/matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if s)
table=str.maketrans(mapping)
def normal(s): return s.translate(table)
def word(c): return c=='_' or c.isalnum()
def compile_case(lines):
    events=defaultdict(list)
    W=1
    for i,s in enumerate(lines):
        parts=re.split(r'([&~])',s)
        spec=[]
        for seg in parts[::2]:
            t=2 if seg.endswith('{2,}') else 1
            alts=set()
            for a in seg.removesuffix('{2,}').split('|'):
                w=a.removeprefix(r'\b').removesuffix(r'\b')
                if i%2: w=normal(w)
                assert w and not any(c in w for c in r'\{}'),s
                W=max(W,len(normal(w)))
                alts.add((w,a.startswith(r'\b') and word(w[0]),a.endswith(r'\b') and word(w[-1])))
            spec.append((t,alts))
        for j,(t,alts) in enumerate(spec):
            if j and parts[2*j-1]=='~':continue
            op='?'; other=''
            if len(spec)==1:
                if t==1: op='d'
                elif len(alts)==1 and not any(next(iter(alts))[1:]):
                    op='c';other=next(iter(alts))[0]
            elif len(spec)==2 and t==1:
                u,rest=spec[1-j]
                if u==1 and len(rest)==1 and not any(next(iter(rest))[1:]):
                    op='v' if parts[1]=='~' else 'p'
                    other=next(iter(rest))[0]
            for w,l,r in alts: events[(i%2,w,l,r)].append((i,j,op,other))
    return W,events
def doc_result(doc,plan,P):
    W,events=plan
    pre=doc.encode()[:P].decode(errors='ignore')
    clean=normal(pre)
    src=[i for i,c in enumerate(pre) for _ in mapping.get(c,c)]
    first=len(pre)-W
    actions={}
    for (fold,w,l,r),owners in events.items():
        v=clean if fold else pre
        at=v.find(w)
        while at!=-1:
            end=at+len(w)
            pos=src[at] if fold else at
            if pos>=len(pre)-W: break
            if (l and at and word(v[at-1])) or (r and end<len(v) and word(v[end])):
                at=v.find(w,at+1)
                continue
            for owner in owners:
                i=owner[0]
                event=(pos,at,owner)
                actions[i]=min(actions.get(i,event),event)
            break
    if not actions:return 'N'
    found=0;check=0;nf=False
    vfold=None
    capped=sorted(actions.values())
    for k,(pos,at,(i,j,op,w)) in enumerate(capped):
        if k>=B or check>=B:return 'T'
        if op=='?':return 'U'
        if op=='d':ok=True
        else:
            if i%2 and vfold is None:vfold=normal(doc)
            v=vfold if i%2 else doc
            nf|=bool(i%2)
            check+=1
            ok=v.find(w,at+1 if op=='c' else 0)>=0
            if op=='v':ok=not ok
        if ok:found+=1
        if found and (k+1==len(capped) or pos<capped[k+1][0]):
            return 'D' if check==0 else ('P' if nf else 'p')
    return 'F'
panels={'novel-s':'continuum/unstable/novel','novel-hold-s':'continuum/unstable/novel','natural-cjk':'rethink/mine/compounds','natural-other':'rethink/mine/compounds','language-s':'continuum/unstable/language','fresh-eval':'flow/data','hold-eval':'horizon/hold/data','confirm-eval':'flow/confirm-log/work/data','rules-eval':'horizon/scope-log/ordinary'}
def run(P,segment='long'):
    report=defaultdict(Counter)
    for panel,dirname in panels.items():
        root=base/dirname/'external'
        rows=defaultdict(list)
        with open(base/f'ongoing/main/runs/{panel}-combined.tsv') as f:
            for r in csv.DictReader(f,delimiter='\t'):
                if r['side']=='1' and '-'+segment+'-' in r['cell'] and 'batch_' not in r['cell']:
                    rows[r['cell']].append(int(r['cpu_ns'])/int(r['passes']))
        cases=[k.split('/')[1] for k in rows if k.endswith('/find')]
        for case in cases:
            name=panel
            if name.startswith('natural-'): name+=' '+re.sub('[0-9]','',case.split('-')[2])
            rules=(root/(case+'.rules')).read_text().splitlines()
            plan=compile_case(rules)
            docs=(root/(case+'.docs')).read_text().splitlines()
            d=Counter(doc_result(doc,plan,P) for doc in docs)
            n=d.total()
            d['docs']=n; d['cases']=1
            for key in 'DpcvPCV':
                d['ok']+=d[key]
            d['raw']=sum(d[k] for k in 'pcv')
            d['fold']=sum(d[k] for k in 'PCV')
            d['one']=sum(d[k] for k in 'cC')
            d['veto']=sum(d[k] for k in 'vV')
            d['find']=statistics.median(rows['external/'+case+'/find'])/1e6
            d['pos']=statistics.median(rows['external/'+case+'/find_all_into'])/1e6
            d['all']=sum(statistics.median(v) for k,v in rows.items() if k.startswith('external/'+case+'/'))/1e6
            d['covered']=d['find']*d['ok']/n
            report[name].update(d)
    cols='cases docs N T U F D raw fold ok one veto find pos all covered'.split()
    print(segment,P,*cols)
    for name,row in report.items(): print(name,*(round(row[k],3) for k in cols))
for B in (1,4):
    print("Budget", B)
    run(256)

