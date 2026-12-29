"""Static Quads width/capacity opportunities on the ordinary mixed-expression dictionaries."""
import re
from pathlib import Path
from collections import Counter
from argparse import ArgumentParser
p=ArgumentParser(description=__doc__)
p.add_argument('--scratch', type=Path, default=Path('/workspace/scratch'))
p.add_argument('--repo', type=Path, default=Path(__file__).resolve().parent/'packed')
opts=p.parse_args()
norm=str.maketrans(dict(line.split('\t') for line in (opts.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines()))
folders={'case':'continuum/unstable/novel','languages':'continuum/unstable/language','natural':'rethink/mine/compounds','rules':'horizon/scope-log/ordinary','west':'flow/data','confirm':'flow/confirm-log/work/data','hold':'horizon/hold/data'}
def hash_slot(word):
    return (((int.from_bytes(word[:4],'little')|0x20202020)*0x9e3779b1)&0xffffffff)>>20
def width(words,cap):
    return (16<=len(words)<=cap and all(4<=len(w)<=64 for w in words)
            and any(w[0]<128 for w in words) and max(Counter(map(hash_slot,words)).values())<=16)
totals=Counter()
print('family case entries remapped separatedPossible eligible512 eligible96 eligible48 sparse128 sparse64 sparse32')
for family,root in folders.items():
    base=opts.scratch/root/'external'
    for row in (base/'index.tsv').read_text().splitlines():
        name,kind,n,m=row.split('\t')
        if '-short-' not in name or kind!='mixed':continue
        scopes=[set(),set()]
        remap=ordered=False
        for i,r in enumerate((base/(name+'.rules')).read_text().splitlines()):
            for seg in re.split('[&~]',r):
                ordered |= ('{2,}' in seg and '|' in seg)
                for literal in seg.removesuffix('{2,}').split('|'):
                    w=literal.replace(r'\b','')
                    assert not re.search(r'[{}\\]', w)
                    k=w.translate(norm)
                    remap |= (i%2==0 and k!=w)
                    scopes[i%2].add((k if i%2 else w).encode())
        entries=scopes[0]|scopes[1]
        active=lambda cap: int(not remap and not ordered and width(entries,cap))
        counters=[int(remap),int(remap and any(width(s,512) for s in scopes)),*(active(c) for c in (512,96,48,128,64,32))]
        print(family,name,len(entries),*counters)
        totals.update({k:v for k,v in enumerate(counters)})
        totals['rows']+=1
print('all',totals['rows'],'-',*(totals[i] for i in range(8)))
