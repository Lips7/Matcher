"""Frozen AA CPU-weighted query costs and leave-one-panel-out ranges."""
from collections import defaultdict
from pathlib import Path
import csv, math, statistics as stats, sys
import native_report as n

base=Path(__file__).resolve().parent
weights=defaultdict(dict)
with (base/'weights.tsv').open() as f:
    for r in csv.DictReader(f,delimiter='\t'):
        assert int(r['draws'])>=2
        weights[r['panel']][r['cell']]=r

def load(root,name):
    result={}
    labels={tuple(x.split()[1:5]) for x in (root/'results/labels').read_text().splitlines()}
    requested={'earliest': ('/find','/batch_find'), 'reuse-blocks': ('/find','/batch_find'),
               'paired': ('/find','/batch_find','/find_all_into','/batch_find_all')}.get(root.name)
    for p,cells in weights.items():
        if requested:cells={k:v for k,v in cells.items() if k.endswith(requested)}
        assert (p,name,'on-owners16' if name=='cached16' else 'ax-isolated' if root.name=='cumulative' else 'on-solid16' if name in ('watch26','pair26','joint26') else 'on-views11','on-'+name) in labels,(name,p)
        path=root/'runs'/(p+'-'+name+'.tsv')
        samples=n.read(path)
        seen=set()
        with path.open() as f:
            for row in csv.DictReader(f,delimiter='\t'):
                k=row['cell']
                if k not in cells:assert p.endswith('-eval') and k.split('/')[-1].startswith('batch_');continue
                seen.add(k)
                assert all(row[field]==cells[k][key] for field,key in [('proof','proof'),('units_per_pass','units'),('cpu','cpu')])
        assert seen==cells.keys()
        for k,r in cells.items():
            fixture,api=k.rsplit('/',1)
            assert k not in result
            family=p.replace('-batch','').replace('-eval','')
            cpu,wall=map(stats.median,zip(*samples[k]))
            result[k]=(family,float(r['ns']),math.expm1(cpu),math.expm1(wall),api.startswith('batch_'),fixture)
    assert len(result)==(387*len(requested) if requested else 3096)
    return result

def score(name,data):
    print('worker scope mode n cpu_fixed wall_fixed worst_drop best_drop worst_omitted largest_cell_share')
    for batch in [False,True]:
        for group in ['all','short','medium','long','short_medium','complete','witness','other_than_case']:
            def accept(k,v):
                if v[4]!=batch:return False
                if group=='all':return True
                if group=='complete':return 'find_all' in k or 'match_ids' in k
                if group=='witness':return k.endswith('is_match')
                if group=='short_medium':return '-long-' not in k
                if group=='other_than_case':return not v[0].startswith('novel')
                return '-'+group+'-' in k
            rows=[v for k,v in data.items() if accept(k,v)]
            if not rows: continue
            def weighted(table,i):
                return math.fsum(r[1]*r[i] for r in table)/math.fsum(r[1] for r in table)
            byfamily={family:weighted([r for r in rows if r[0]!=family],2) for family in sorted(set(r[0] for r in rows))}
            worst=max(byfamily,key=byfamily.get)
            largest=max(r[1] for r in rows)/math.fsum(r[1] for r in rows)
            print(name,group,'batch' if batch else 'single',len(rows),*(f'{x:+.2%}' for x in
                 [weighted(rows,2),weighted(rows,3),byfamily[worst],min(byfamily.values())]),worst,f'{largest:.2%}')

if __name__=='__main__':
    for name in sys.argv[2:]:
        score(name,load(Path(sys.argv[1]),name))
