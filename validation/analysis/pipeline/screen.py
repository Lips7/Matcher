"""Check the whole original ordinary mixed dictionary set structurally. No benchmark work."""
from exposure import *
roots_all={'case':'continuum/unstable/novel','langs':'continuum/unstable/language',
       'natural':'rethink/mine/compounds','rules':'horizon/scope-log/ordinary',
       'west':'flow/data','confirm':'flow/confirm-log/work/data','hold':'horizon/hold/data'}
seen=set();counts=defaultdict(Counter);dispositions=defaultdict(Counter)
out=[]
for family,rel in roots_all.items():
    root=S/rel/'external'
    for row in (root/'index.tsv').read_text().splitlines():
        name,kind,nd,nw=row.split('\t')
        if kind!='mixed':continue
        lang,width,band=name.split('-',2)
        lines=(root/(name+'.rules')).read_text().splitlines()
        assert name not in seen and len(lines)==int(nw)
        seen.add(name)
        groups,facts,rules=parse(lines)
        words=[k.encode() for k,rs in groups.items() for _ in rs]
        folded=(len(words)>=4 and all(re.search(b'[a-z]',k) and not re.search(b'[A-Z]',k) for k in words)
            and (len(words)>64 or sum(map(len,words))<=512)
            and len({k[0] for k in words if k[:1].isascii()})>=4)
        why=classify(groups,folded)
        counts[family,width][why]+=1
        dispositions[width][why]+=1
        out.append((family,name,width,band,why,len(words),len(set(b''.join(words))),min(map(len,words)),max(map(len,words)),sum(len(r) for rs in groups.values() for r in rs.values())))
assert len(seen)==387
assert seen==set(n for n,api in samples())
with (here/'screen.tsv').open('w') as fp:
    print('family','name','width','band','why','keys','alphabet','min_len','max_len','subscribers',sep='\t',file=fp)
    for row in out:print(*row,sep='\t',file=fp)
for (fam,w),counts in sorted(counts.items()):
    print(fam,w,sorted(counts.items()))
for w,counts in sorted(dispositions.items()):print('total',w,sorted(counts.items()))
