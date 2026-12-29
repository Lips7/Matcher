"""Offline lexical posting traffic model. No scanner timing or invocation."""
from pathlib import Path
from collections import Counter, defaultdict, deque
from argparse import ArgumentParser
import re
p=ArgumentParser(description=__doc__)
p.add_argument('--scratch',type=Path,default=Path('/workspace/scratch'))
p.add_argument('--repo',type=Path,default=Path('/workspace/Matcher'))
args=p.parse_args()
norm=dict(line.split('\t',1) for line in (args.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
assert all(norm.values())
def fold(text):
    return ''.join(norm.get(c,c) for c in text)
def guard(key,left,right):
    word=lambda c:c=='_' or c.isalnum()
    return (left and word(key[0]),right and word(key[-1]))
def parse(lines,kind):
    # Positive/negative are coalesced for identical fact conditions. Threshold
    # and all alternatives remain part of identity even at a shared spelling.
    entries=defaultdict(set)
    direct=True
    for i,line in enumerate(lines):
        raw=kind=='expression' or i%2==0
        if '~' in line or '&' in line:direct=False
        for segment in re.split('[~&]',line):
            cnt=2 if segment.endswith('{2,}') else 1
            alts=[]
            for term in segment.removesuffix('{2,}').split('|'):
                literal=term.removeprefix(r'\b').removesuffix(r'\b')
                assert literal and not any(c in literal for c in '{}\\')
                key=literal if raw else fold(literal)
                g=guard(key,term.startswith(r'\b'),term.endswith(r'\b'))
                if cnt>1 or any(g):direct=False
                alts.append((key,g))
            keys=tuple(sorted(set(alts)))
            assert len(keys)==len(set(t for t,g in keys))
            for key,g in keys:entries[key].add((raw,g,cnt,keys))
    assert not direct
    return entries
def events(keys,docs,mixed):
    # AC over projected Unicode words. A list at one node includes distinct
    # remapped aliases. Append suffix reports in decreasing indexed width.
    edges=[{}];outputs=[[]]
    for word in keys:
        key=fold(word) if mixed else word
        u=0
        for c in key:
            if c not in edges[u]:
                edges[u][c]=len(edges);edges.append({});outputs.append([])
            u=edges[u][c]
        outputs[u].append(word)
    fail=[0]*len(edges)
    todo=deque(edges[0].values())
    while todo:
        u=todo.popleft()
        outputs[u].extend(outputs[fail[u]])
        for c,v in edges[u].items():
            parent=fail[u]
            while parent and c not in edges[parent]:parent=fail[parent]
            fail[v]=edges[parent].get(c,0);todo.append(v)
    for text in docs:
        u=0
        for c in (fold(text) if mixed else text):
            while u and c not in edges[u]:u=fail[u]
            u=edges[u].get(c,0)
            if outputs[u]:yield outputs[u]
def stats(name,kind,words,docs):
    mixed=kind=='mixed'
    table=parse(words,kind)
    hashed=[fold(w) if mixed else w for w in table]
    folded=(mixed and len(hashed)>=4 and all(re.search('[a-z]',k) and not re.search('[A-Z]',k) for k in hashed)
            and (len(hashed)>64 or sum(len(k.encode()) for k in hashed)<=512)
            and len({k[0] for k in hashed if k[0].isascii()})>=4)
    rows=Counter({k:len(v) for k,v in table.items()})
    hist=Counter(rows.values())
    counts=Counter(sets=1,singleSets=int(len(hist)==1 and 1 in hist),docs=len(docs),size=sum(len(t.encode()) for t in docs),patterns=len(rows),one=hist[1],two=hist[2],many=len(rows)-hist[1]-hist[2],entries=sum(rows.values()))
    for items in events(table,docs,mixed):
        counts['heads']+=1
        counts['singleHead']+=len(items)==1 and rows[items[0]]==1
        counts['suffix']+=len(items)-1
        for k in items:
            count=rows[k];targets=table[k]
            counts['hits']+=1
            counts['attempts']+=count
            counts['single']+=count==1
            counts['double']+=count==2
            counts['large']+=count>=3
            counts['mixedPair']+=count==2 and len({r for r,*_ in targets})==2
            counts['singleSimple']+=count==1 and all(not any(g) and t==1 for raw,g,t,alts in targets)
            counts['singleRaw']+=count==1 and next(iter(targets))[0]
            counts['singleFactId']+=int(count==1 and all(not any(g) and t==1 and not raw for raw,g,t,_ in targets))
            counts['singleTable']+=len(hist)==1 and 1 in hist
            counts['guard']+=sum(any(g) for raw,g,t,alts in targets)
            counts['counted']+=sum(t>1 for raw,g,t,alts in targets)
    return folded,counts
roots={'novel':'continuum/unstable/novel','language':'continuum/unstable/language','natural':'rethink/mine/compounds','rules':'horizon/scope-log/ordinary','west':'flow/data','confirm':'flow/confirm-log/work/data','hold':'horizon/hold/data','scale':'ongoing/third/scale/data','shared':'ongoing/fourth/share/data'}
if __name__ == '__main__':
    totals=defaultdict(Counter)
    for panel,root in roots.items():
        folder=args.scratch/root/'external'
        for line in (folder/'index.tsv').read_text().splitlines():
            name,kind,n,m=line.split('\t')
            if kind not in ('expression','mixed'): continue
            if '-long-' in name:continue
            words=(folder/f'{name}.rules').read_text().rstrip('\n').split('\n')
            docs=(folder/f'{name}.docs').read_text().rstrip('\n').split('\n')
            assert len(words)==int(m) and len(docs)==int(n)
            folded,c=stats(name,kind,words,docs)
            if panel in ('west','hold','confirm'):
                category='logic' if kind=='expression' else 'western'
            else:category=panel
            label='extra' if category in ('logic','scale','shared') else 'ordinary'
            band='medium' if '-medium-' in name else 'short' if '-short-' in name else '480'
            for tag in (category,label):
                totals[tag,band]+=c
                totals[tag,'all']+=c
            if folded:
                totals[label+'-fold',band]+=c
                totals[label+'-fold','all']+=c
                totals[category+'-fold','all']+=c
    columns='sets singleSets docs size patterns one two many entries heads singleHead suffix hits single double large mixedPair singleSimple singleRaw singleFactId singleTable attempts guard counted'.split()
    print('group width',*columns)
    for (category,width),r in sorted(totals.items()):print(category,width,*(r[k] for k in columns))
