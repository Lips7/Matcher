from pathlib import Path
import sys,subprocess,csv
from collections import Counter
def measured(path,case,q,new):
    out=subprocess.check_output([path,case,q]+(['--fresh-thread'] if new else []),text=True)
    r=list(csv.DictReader(out.splitlines(),delimiter='\t'))
    assert [x['phase'] for x in r]==['fresh' if new else 'first','reuse']
    return [[int(x[k]) for k in ('alloc_or_realloc','peak_extra_bytes','net_bytes')] for x in r]
cases=Path(sys.argv[1]).read_text().splitlines()
print('cell','exe','phase','allocations','peak','net',sep='\t')
sums=Counter()
for cell in cases:
    case,query=cell.rsplit('/',1)
    for exe in sys.argv[2:]:
        for new in [False,True]:
            rows=measured(exe,case,query.replace('reuse,reuse','reuse'),new)
            for label,row in zip(['fresh','fresh-reuse'] if new else ['first','reuse'],rows):
                print(cell,Path(exe).name,label,*row,sep='\t')
                for k,v in enumerate(row):sums[Path(exe).name,label,k]+=v
for e,l in sorted({(e,l) for e,l,k in sums}):print(e,l,*(sums[e,l,k] for k in range(3)),file=sys.stderr)
