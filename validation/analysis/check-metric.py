"""Cross-check all fixed API weights against the independent raw row calculation."""
import sys
from pathlib import Path
import csv,statistics,math
from collections import defaultdict
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here/'metrics/scripts/perf'))
import native_report as n
sources=[here.parent/part for part in ('twelfth/contracts','twelfth/shifted','thirteenth/translation')]
per=defaultdict(dict)
for r in csv.DictReader((here/'costs/weights.tsv').open(),delimiter='\t'):
    per[r['panel']][r['cell']]=r
tot=0
for panel,rows in per.items():
    files=[source/'runs'/(panel+'-aa.tsv') for source in sources]
    plan={}
    samples=n.read(sources[0]/'runs'/(panel+'-source12.tsv'),plan=plan)
    weights=n.fixed_weights(files,samples,plan)
    for k,r in rows.items():
        units,(cpu,wall)=weights[k]
        assert int(r['units'])==units and cpu==wall and math.isclose(cpu/units,float(r['ns']),rel_tol=1e-11)
        tot+=1
    print(panel,len(rows),'verified',flush=True)
assert tot==3096
print(tot,'fixed CPU weights verified')
