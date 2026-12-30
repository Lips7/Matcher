"""Restrict envelope totals to the multikey non-ASCII groups of the experiment."""
from collections import defaultdict,Counter
import csv
from count import D,fold
OUT=defaultdict(Counter)
latest=None
for row in csv.DictReader(open('detail.tsv'),delimiter='\t'):
    shape=row.pop('shape');unit=row.pop('unit');i=int(row.pop('row'))
    if (shape,unit)!=latest:
        latest=shape,unit
        texts=(D/f'{unit}-{shape}.docs').read_text().splitlines()
        keys={fold(w) for j,w in enumerate((D/f'{unit}-{shape}.rules').read_text().splitlines()) if shape=='normalize' or j%2==1}
        assert len(keys)>1
        nonascii=not all(w.isascii() for w in keys)
    # ASCII input removes non-ASCII-only subscribers from the mixed groups.
    if not nonascii or shape=='mixed' and texts[i].isascii() or int(row['merged_or_pruned']):continue
    assert int(row['stream'])==0
    for key in ['all',unit.split('-')[1]]:
        OUT[shape,key].update({k:int(v) for k,v in row.items()})
fields='rows src base_B cap_B probe32_B probe64_B probe128_B adaptive_B base_settled probe64_settled probe64_redo_B adaptive_settled adaptive_redo_B'.split()
print('shape','band',*fields,sep='\t')
for key,c in OUT.items():
    print(*key,*[c[field] for field in fields],sep='\t')
