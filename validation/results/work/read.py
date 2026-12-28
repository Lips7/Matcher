"""Count work in warmed, verified query passes (independent of timing)."""
from pathlib import Path
from csv import DictReader
from collections import Counter
import sys
root=Path(__file__).parent
def read(path):
    data={}
    for t in sorted(path.glob("*.tsv")):
        rows=list(DictReader(t.open(),delimiter='\t'))
        for r in rows:
            cols=list(r)
            k=(t.stem,*[r[s] for s in cols[:5]])
            assert k not in data
            data[k]=Counter({s:int(r[s]) for s in cols[5:]})
    return data
a,b=(read(root/name) for name in sys.argv[1:3])
assert a and a.keys()==b.keys(),(len(a),len(b),list(a.keys()^b.keys())[:2])
print(f'{len(a)} queries with matching fixture, API, document count and result digest')
for kind in ['short','medium','long','prefix','corpus','all']:
    for mode in ['any','first','exhaustive','batch']:
        cells=[k for k in a if {'short':k[0] in ('fresh','confirm') and '-short-' in k[2] and k[2].endswith(('frequent','midrank')), 'medium':k[0] in ('fresh','confirm') and '-medium-' in k[2] and k[2].endswith(('frequent','midrank')), 'long':k[0] in ('fresh','confirm') and '-long-' in k[2] and k[2].endswith(('frequent','midrank')), 'prefix':k[0]=='prefix','corpus':k[0] in ('corpus-dev','holdout'),'all':True}[kind] and {'any':k[3] in ('is_match','find_any'),'first':k[3]=='find','exhaustive':k[3] in ('match_ids_into','find_all_into'),'batch':k[3].startswith('batch_')}[mode]]
        x,y=[sum((r[k] for k in cells),Counter()) for r in (a,b)]
        print(kind,mode,len(cells),' '.join(f'{s}={x[s]}->{y[s]}' for s in sorted(x.keys()|y.keys()) if x[s]!=y[s]))
