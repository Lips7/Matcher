"""Raw dictionary length census. Form and width gates only, no matcher."""
from pathlib import Path
from collections import Counter
r=Path('/workspace/scratch')
for f in sorted((r/'recover-panel/target/bench-data').glob('*.txt')):
    ws=f.read_bytes().splitlines()
    print('builtin',f.name,len(ws),min(map(len,ws)),max(map(len,ws)),sum(len(w)==3 for w in ws))
print('panel uniqueEligibleShape uniqueTriples totalTerms totalTriples triplesPerDictionary')
visited=set();overall=Counter()
for d in ['flow','horizon','rethink','continuum','ongoing']:
    for f in sorted((r/d).glob('*/external/index.tsv'))+sorted((r/d).glob('*/*/external/index.tsv'))+sorted((r/d).glob('*/*/*/external/index.tsv')):
        if any(z in str(f) for z in ('package/','archive/','replay','smoke1','/target/','-target/')):continue
        total=Counter();seen=set();triples=[]
        for row in f.read_text().splitlines():
            case,kind,files,n=row.split('\t')
            if kind!='literal' or not 17<=int(n)<=192:continue
            data=f.with_name(case+'.rules')
            if not data.exists():continue
            words=tuple(sorted(set(data.read_bytes().splitlines())))
            if not 17<=len(words)<=192 or not all(3<=len(w)<=64 for w in words) or words in seen:continue
            seen.add(words)
            c=sum(len(w)==3 for w in words)
            counts=Counter(eligible=1,triples=int(c>0),terms=len(words),tri=c)
            total.update(counts)
            if c:triples.append(c)
            if words not in visited:overall.update(counts);visited.add(words)
        if seen:print(f.parent.parent.relative_to(r),total['eligible'],total['triples'],total['terms'],total['tri'],dict(Counter(triples)))
print('union',dict(overall))
