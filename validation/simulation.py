"""Join paired, release CPU and wall costs with simulated callgrind slopes."""
import csv,functools,statistics,math,sys
from pathlib import Path
base=Path(__file__).resolve().parent
work=base/'work'
sys.path.insert(0,str(base/('main' if (base/'main/runs').is_dir() else 'final')))
from summary import read,root,n

@functools.cache
def proofs(panel):
    with (root/'runs'/(panel+'-stack6.tsv')).open() as f:
        return {r['cell']:r['units_per_pass']+' '+r['proof'] for r in csv.DictReader(f,delimiter='\t')}

def slopes(side,cell,proof):
    def events(p):
        path=work/(cell.replace('/','-')+'-on-'+side+'-'+str(p))
        assert path.with_suffix('.out').read_text().splitlines()[-1]==proof,(cell,side,p)
        row=next(row.split()[1:] for row in path.with_suffix('.log').read_text().splitlines() if row.startswith('totals:'))
        assert len(row)==13
        return tuple(map(int,row))
    return [(b-a)/20 for a,b in zip(events(10),events(30))]

print('cell baseline_CPU_ns_per_doc gCPU gWall flag Ir Dr Dw Bc Bcm D1mr D1mw I1mr')
for cell in (work/'cells').read_text().splitlines():
    name=cell.split('/')[1]
    if name.startswith(('hihdtb-', 'hehtb-')): panel='shift-'+name.split('-')[1]
    elif '-head' in name or '-tail' in name: panel='natural-'+('cjk' if name.split('-')[0] in {'ja','zh','ko'} else 'other')
    else: panel='unseen-batch' if '/batch_' in cell else 'unseen'
    samples,cost,drift=read(panel,'stack6')
    pairs=samples[cell]
    delta=[math.expm1(statistics.median(xs)) for xs in zip(*pairs)]
    events=[slopes(side,cell,proofs(panel)[cell]) for side in ('bounded','stack6')]
    a,b=events
    units,clocks=cost[cell]
    def change(i):
        if a[i]<1:return 'n/a'
        return f'{b[i]/a[i]-1:+.2%}'
    print(cell,f'{clocks[0]/units:.1f}',*(f'{d:+.2%}' for d in delta),n.direction(pairs,drift),*(change(i) for i in (0,1,2,9,10,4,5,3)))
