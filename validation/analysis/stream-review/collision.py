"""Offline cost of first owned collision on the original 8192-byte block layout."""
from routes import *
with (root/'routes.tsv').open() as f: routes={r['name']:r for r in csv.DictReader(f,delimiter='\t')}
measures=defaultdict(Counter)
def hook(name,n,ends,h):
    m=measures[name]
    for begin in range(0,n,8192):
        start=max(begin-h,0)
        limit=min(n,begin+8192)
        if limit-begin <64:continue
        length=limit-start
        stride=max(0,length-h)//6
        width=length-5*stride
        cells=Counter()
        for j in ends:
            if begin<j<=limit:
                step=j-1-start if j-start<=width else (j-1-start-width)%stride+width-stride
                cells[step]+=1
        k=min((step+1 for step,num in cells.items() if num>1),default=0)
        m.update(blocks=1,own=limit-begin,cols=width,accept=sum(cells.values()),nonempty=len(cells),multi=sum(x>1 for x in cells.values()),switch=int(k>0),replay=k,dense=width-k if k else 0)
for tag,subdir in roots.items():
    path=scratch/subdir/'external'
    for line in (path/'index.tsv').read_text().splitlines():
        name,kind,nd,nw=line.split('\t')
        if name in routes and int(routes[name]['admit']):check(path,name,kind,int(nd),hook)
cols='blocks own cols accept nonempty multi switch replay dense'.split()
with (root/'collision.tsv').open('w') as out:
    print('name',*cols,sep='\t',file=out)
    for name,c in sorted(measures.items()):print(name,*(c[k] for k in cols),sep='\t',file=out)
