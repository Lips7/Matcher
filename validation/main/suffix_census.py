"""Static scan census for generated expression fixtures. No matcher binaries needed."""
from collections import Counter
import re
from pathlib import Path
import sys,csv
base=Path('/workspace/scratch')
mapping=dict(s.split('\t',1) for s in Path('/workspace/Matcher/matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if s)
def normal(s): return ''.join(mapping.get(c,c) for c in s)
def terms(rule):
    for seg in re.split(r'[&~]', rule):
        for alt in re.sub(r'\{[0-9,]+\}$','',seg).split('|'):
            w=alt.removeprefix(r'\b').removesuffix(r'\b')
            assert w and not any(ch in w for ch in '\\{}'),(rule,w)
            yield w
def plan():
    for name, d in [('novel','continuum/unstable/novel'), ('language','continuum/unstable/language'),('natural','rethink/mine/compounds'), ('fresh','flow/data'), ('confirm','flow/confirm-log/work/data'), ('hold','horizon/hold/data'),('ordinary','horizon/scope-log/ordinary'),('alternate','rethink/mine/data'),('veto','continuum/plan/veto')]:
        root=base/d/'external'
        for row in (root/'index.tsv').read_text().splitlines():
            case,scope,docs,pattern_count=row.split('\t')
            if scope!='mixed' and scope!='expression': continue
            lang,band,tag=case.split('-',2)
            rules=(root/(case+'.rules')).read_text().splitlines()
            raw=set(); folded=set()
            for i,rule in enumerate(rules):
                if scope=='mixed' and i%2:folded.update(normal(w) for w in terms(rule))
                else:raw.update(terms(rule))
            keys=sorted(set(normal(w) for w in raw)|folded)
            source=sorted(raw|folded)
            unstable=any(normal(w)!=w for w in raw)
            docs=(root/(case+'.docs')).read_text().splitlines()
            yield name,lang,band,tag,rules,keys,source,unstable,docs

for name,lang,band,tag,rules,keys,source,unstable,docs in plan():
    if not unstable or band!='medium' or keys[len(keys)//2][0].isascii():continue
    n=min(4,min(map(len,keys)))
    cnt=Counter(k[-n:] for k in keys)
    ch=lookups=verify=actual=0
    branches=Counter()
    for doc in docs:
        t=normal(doc)
        ch+=len(t)
        for end in range(n,len(t)+1):
            hits=cnt.get(t[end-n:end],0)
            lookups+=bool(hits);verify+=hits
    print(name,lang,tag,len(keys),n,max(cnt.values()),round(100*lookups/ch,2),round(100*verify/ch,2),sum(len(k)<=n for k in keys))
