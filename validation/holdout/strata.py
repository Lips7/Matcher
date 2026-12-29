"""Check all pairs against the frozen external oracle; report both dictionary densities."""
from pathlib import Path
import csv
from summary import report
here=Path(__file__).resolve().parent
with (here/'expected.tsv').open() as stream:
    expected={r['cell']:(r['proof'],r['units_per_pass']) for r in csv.DictReader(stream,delimiter='\t')
              if r['cell'].endswith(('/is_match','/batch_is_match')) and '-long-' not in r['cell']}
assert len(expected)==72
for name in ('aa','source12','cert14','direct14'):
    seen={}
    for path in sorted((here/'runs').glob('more-*-'+name+'.tsv')):
        with path.open() as stream:
            for r in csv.DictReader(stream,delimiter='\t'):
                k=r['cell']
                assert (r['proof'],r['units_per_pass'])==expected[k],(k,name)
                seen[k]=seen.get(k,0)+1
    assert seen.keys()==expected.keys() and set(seen.values())=={48}
    print(name,len(seen),'cells match expectations')
    if name=='aa':continue
    kinds={k.split('/')[-2].split('-')[3] for k in seen}
    assert len(kinds)==2
    for kind in ['both']+sorted(kinds):
        for width in ('short','medium','primary'):
            def select(k):
                parts=k.split('/')[-2].split('-')
                return (parts[3]==kind or kind=='both') and (parts[2]==width or width=='primary' and parts[2]!='long')
            report(kind+'-'+width,'more-fr more-de more-es',name,select=select)
