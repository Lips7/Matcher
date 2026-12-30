"""Compare a single implementation change within each identical public contract."""
import csv,hashlib
from pathlib import Path
here=Path(__file__).resolve().parent
def key(x):return hashlib.sha256(repr(x).encode()).digest()
inputs=list(csv.reader((here/'../scope/prepared/cross.tsv').open(),delimiter='\t'))
assert len(inputs)==144
for cpu in range(5):
    source=sorted(inputs,key=lambda r:hashlib.sha256(r[1].encode()).digest())[cpu::5]
    train=[]
    for band in ('short','medium','long'):
        for batch in (False,True):
            prefix='batch_' if batch else ''
            api=['match_ids','find_all'] if batch else ['match_ids_into','find_all_into']
            rows=[]
            for row in source:
                if row[3]!=band:continue
                cell='external/'+row[1]+'-mixed/'+prefix
                rows += [cell+op for op in api]
                # One unchanged contract per fixture and per mode, balanced within each stage.
                rows.append(cell+['find','is_match'][key(row)[0]%2])
            train.extend(sorted(rows,key=key))
    for n in range(0,len(train),24):
        (here/'plans'/f'{cpu}-{n//24:02d}.txt').write_text(''.join(k+'\n' for k in train[n:n+24]))
cells=[r for p in (here/'plans').glob('*.txt') for r in p.read_text().splitlines()]
assert len(cells)==len(set(cells))==864
print(len(cells),'queries')
