"""Static model of adaptive11. No instrumented matcher."""
from routes import *
with (root/'routes.tsv').open() as f: routes={r['name']:r for r in csv.DictReader(f,delimiter='\t')}
measures=defaultdict(Counter)
def hook(name,n,ends,h):
    m=measures[name];m.update(rows=1,own=n,hits=len(ends))
    if n<768:
        m.update(direct=1,dense=n,dense_hits=len(ends))
        return
    begin=0
    while begin<n:
        start=max(begin-h,0)
        limit=min(n,begin+(384 if begin==0 else 8192))
        length=limit-start
        stride=max(0,length-h)//6
        width=length-5*stride
        owned=[i-start for i in ends if begin<i<=limit]
        per=Counter(0 if i<=width else (i-width-1)//stride+1 for i in owned)
        if begin==0:
            m.update(probe_hits=len(owned),probe_bytes=384,probe=1)
        if limit-begin<64 or max(per.values(),default=0)>341:
            m.update(overflow=1,dense=n-begin,dense_hits=sum(i>begin for i in ends))
            return
        if limit<n and 16*len(owned)>=limit-begin:
            m.update(decision=1,prefix=int(begin==0),dense=n-limit,dense_hits=sum(i>limit for i in ends))
            return
        begin=limit
for tag,subdir in roots.items():
    path=scratch/subdir/'external'
    for line in (path/'index.tsv').read_text().splitlines():
        name,kind,nd,nw=line.split('\t')
        if name in routes and int(routes[name]['admit']):check(path,name,kind,int(nd),hook)
cols='rows own hits probe probe_bytes probe_hits direct decision prefix overflow dense dense_hits'.split()
with (root/'adaptive.tsv').open('w') as out:
    print('name',*cols,sep='\t',file=out)
    for name,c in sorted(measures.items()):print(name,*(c[k] for k in cols),sep='\t',file=out)
