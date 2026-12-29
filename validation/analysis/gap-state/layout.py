"""Compile-time row and padding model for archived expression dictionaries."""
from pathlib import Path
import re
from collections import Counter,deque, defaultdict

root=Path(__file__).resolve().parent
scratch=root.parents[2]
fold=str.maketrans(dict(l.split('\t') for l in (root/'source/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines()))
dense=dict(l.split('\t') for l in (root.parents[1]/'eleventh/evidence/active.tsv').read_text().splitlines())
panels={'case':'continuum/unstable/novel','rules':'horizon/scope-log/ordinary','fresh':'flow/data',
        'confirm':'flow/confirm-log/work/data','hold':'horizon/hold/data',
        'books':'ongoing/eleventh/books/fixed/data','held':'ongoing/tenth/held/data'}
def shape(keys):
    edges=[{}];accepted=[False]
    for word in keys:
        p=0
        for x in word:
            if x not in edges[p]:
                edges[p][x]=len(edges)
                edges.append({})
                accepted.append(False)
            p=edges[p][x]
        accepted[p]=True
    todo=deque(edges[0].values())
    fail=[0]*len(edges)
    while todo:
        p=todo.popleft()
        accepted[p]|=accepted[fail[p]]
        for x,q in edges[p].items():
            r=fail[p]
            while r and x not in edges[r]:r=fail[r]
            fail[q]=edges[r].get(x,0)
            todo.append(q)
    return len(edges),sum(accepted),len(set(b''.join(keys)))+1

def cells():
    for panel,path in panels.items():
        d=scratch/path/'external'
        for line in (d/'index.tsv').read_text().splitlines():
            name,kind,nd,nr=line.split('\t')
            if kind!='mixed' or ('-long-' not in name and panel!='held'):continue
            words=set()
            for i,rule in enumerate((d/(name+'.rules')).read_text().splitlines()):
                for key in re.split('[~&|]',rule):
                    key=key.replace(r'\b','').removesuffix('{2,}')
                    assert key and not any(c in key for c in '{}\\'),key
                    words.add(key if i%2==0 else key.translate(fold))
            keys=[w.translate(fold).encode() for w in words]
            if not (len(keys)>=4 and all(re.search(b'[a-z]',k) and not re.search(b'[A-Z]',k) for k in keys)
                    and (len(keys)>64 or sum(map(len,keys))<=512)
                    and len({k[0] for k in keys if k[:1].isascii()})>=4):continue
            n,a,w=shape(keys)
            size=n*w
            cut=(n-a)*w
            power=1<<(cut-w).bit_length()
            gap=max(0,power-cut)
            maxgap=4*(n*(1<<(w-1).bit_length())-size)
            assert maxgap+4*size<=10<<20
            yield (panel,name,dense.get(name,'-'),n,a,w,4*size,4*cut,4*gap,maxgap)

stats=defaultdict(Counter)
with (root/'layouts.tsv').open('w') as f:
    print('panel name dense n heads width bytes cutoffBytes gapBytes slack'.replace(' ','\t'),file=f)
    for row in cells():
        print(*row,file=f,sep='\t')
        panel,name,kind,n,a,w,size,cut,gap,slack=row
        tags=['all',panel]
        if kind!='-': tags+=['dense','dense-'+kind]
        for tag in tags:
            q=stats[tag]
            q.update(sets=1,size=size,gap=gap,free=int(gap==0),slack=int(gap<=slack),admitted=int(size+gap <= 2<<20))
            for label,lim in [('32k',32768),('64k',65536),('128k',131072),('256k',262144),('512k',524288),('1m',1048576),('half',size//2)]:
                if gap<=lim:q[label]+=1;q[label+'-bytes']+=gap
fields='sets size gap free slack admitted 32k 64k 128k 256k 512k 1m half 256k-bytes 512k-bytes half-bytes'.split()
print('family',*fields)
for tag,q in sorted(stats.items()):print(tag,*(q[k] for k in fields))
