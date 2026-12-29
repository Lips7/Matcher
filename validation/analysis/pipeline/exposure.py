"""Cost and opportunity of the bounded scalar position-column prototype on stored data."""
from census import *
from collections import defaultdict
from statistics import median
from pathlib import Path
import csv

def classify(groups,folded):
    if not folded:return "unfolded"
    if any(k!=w for k,rs in groups.items() for w in rs):return "remap"
    keys=[k.encode() for k in groups]
    if min(map(len,keys))>3:return "long_keys"
    if max(map(len,keys))>16:return "wide"
    if sum(len(t) for rs in groups.values() for t in rs.values())>64:return "subscribers"
    if len(set(b"".join(keys)))>31:return "alphabet"
    return "pilot"

def samples():
    panels='natural-other natural-cjk novel-s novel-hold-s language-s fresh-eval confirm-eval hold-eval rules-eval'
    d=defaultdict(list)
    for panel in panels.split():
        file=O/'twelfth/contracts/runs'/f'{panel}-source12.tsv'
        for row in csv.DictReader(file.open(),delimiter='\t'):
            _,fixture,api=row['cell'].split('/')
            if row['side']!='0' or api.startswith('batch'):continue
            d[fixture,api].append(int(row['cpu_ns'])/int(row['passes'])/int(row['units_per_pass']))
    assert len(d)==1548 and {len(v) for v in d.values()}=={16}
    return {k:median(v) for k,v in d.items()}

def logical(groups,docs):
    checks=[(k,k.encode(),entry) for k,rs in groups.items() for entries in rs.values() for entry in entries]
    stride=65-max(len(w) for k,w,e in checks)
    C=Counter(sets=1,checks=len(checks))
    for text in docs:
        normal=text.translate(fold)
        data=normal.encode()
        offsets={}; src=[];stop=[]
        offset=0
        for i,ch in enumerate(text):
            for part in norm.get(ch,ch):
                offsets[offset]=len(src)
                src.append(i);stop.append(i+1)
                offset+=len(part.encode())
        assert offset==len(data)
        active=set(range(len(checks)))
        seen=Counter()
        pos=0
        while pos<len(data) and active:
            block=data[pos:pos+64]
            used=stride if pos+64<len(data) else len(block)
            eq=defaultdict(int)
            C['blocks']+=1
            C['class_updates']+=len(block)
            C['clears']+=32
            for j,b in enumerate(block):eq[b]|=1<<j
            C['active']+=len(active)
            empty=True
            for i in tuple(active):
                key,spelling,(fact,raw,n,g)=checks[i]
                m=(1<<used)-1
                for j,b in enumerate(spelling):
                    m &= eq[b]>>j
                    C['tap']+=1
                    if not m:break
                if m: C['nonempty']+=1
                while m:
                    empty=False
                    p=offsets[pos+(m&-m).bit_length()-1]
                    q=p+len(key)
                    m &= m-1
                    a,b=src[p],stop[q-1]
                    C['verify']+=1
                    if raw and text[a:b]!=key:
                        C['raw_failed']+=1;continue
                    if g and not (approve(text,a,b,g) if raw else approve(normal,p,q,g)):
                        C['guard_failed']+=1;continue
                    C['accept']+=1
                    seen[i]+=1
                    if seen[i]==n:
                        C['cross']+=1
                        active.remove(i)
                        break
            C['empty_blocks']+=empty
            pos+=used
        C['docs']+=1
        C['bytes']+=len(data)
        C['done']+=not active
    return C

def run():
    classifications=defaultdict(Counter)
    rows=defaultdict(Counter)
    inputs={}
    detail=[]
    data=list(corpus())
    # Collect eligibility before reading any utility tables.
    for family,name,width,band,docs,groups,facts,rules,folded in data:
        why=classify(groups,folded)
        classifications[family][why]+=1
        if why!='pilot':continue
        inputs[name]=width
        c=logical(groups,docs)
        rows[family,width]+=c
        detail.append((family,name,c))
    fields=sorted({k for *_,c in detail for k in c})
    print('family width',*fields)
    for key,c in sorted(rows.items()):
        print(*key,*(c[k] for k in fields))
    print('screened (case only includes folded sets)')
    for family,counts in sorted(classifications.items()):print(family,sorted(counts.items()))
    with (here/'exposure.tsv').open('w') as fp:
        print('family','fixture',*fields,sep='\t',file=fp)
        for family,name,c in detail:print(family,name,*(c[k] for k in fields),sep='\t',file=fp)
    print('pilot keys',*sorted(inputs))
    cost=samples()
    print('historical view-side CPU per complete or all API cell')
    print('width group exposed_n all_n exposed_ns all_ns pct')
    for width in ('short','medium','long','all'):
        for group in ('positions','ids','complete','all'):
            part={}
            for (name,api),m in cost.items():
                if width!='all' and f'-{width}-' not in name:continue
                if group=='positions' and api!='find_all_into':continue
                if group=='ids' and api!='match_ids_into':continue
                if group=='complete' and api not in ('find_all_into','match_ids_into'):continue
                part[name,api]=m
            exposed=[v for (name,api),v in part.items() if name in inputs and api!='is_match']
            print(width,group,len(exposed),len(part),round(sum(exposed)),round(sum(part.values())),f'{sum(exposed)/sum(part.values()):.2%}')
    print('cost by band for folded complete API cells')
    for width in ('short','medium','long'):
        chosen={k:v for k,v in cost.items() if f'-{width}-' in k[0] and k[1] in ('match_ids_into','find_all_into')}
        for band in ('case24','case128','case512'):
            members={n for family,n,w,b,_,_,_,_,_ in data if family=='case' and b==band}
            print(width,band,len(members)//3,f'{sum(v for (n,a),v in chosen.items() if n in members)/sum(chosen.values()):.2%}')
if __name__=='__main__':run()
