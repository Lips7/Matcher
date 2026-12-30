"""One-group collection. Keep ID calls as the negative control."""
import csv, hashlib
from pathlib import Path
here=Path(__file__).resolve().parent
def key(s):return hashlib.sha256(s.encode()).digest()
cases=list(csv.reader((here/'../scope/prepared/cross.tsv').open(),delimiter='\t'))
assert len(cases)==144
for cpu in range(5):
    group=sorted(cases,key=lambda row:key(row[1]))[cpu::5]
    cells=[]
    for batch in ('','batch_'):
        for band in ('short','medium','long'):
            block=[]
            for row in group:
                if row[3]!=band:continue
                label='external/'+row[1]+'-normalize/'+batch
                for api in ['find_all','match_ids']:
                    block.append(label+api+('' if batch else '_into'))
            cells.extend(sorted(block,key=key))
    for n in range(0,len(cells),32):
        (here/'plans'/f'{cpu}-{n//32:02d}.txt').write_text(''.join(k+'\n' for k in cells[n:n+32]))
all_cells=[k for p in (here/'plans').glob('*.txt') for k in p.read_text().splitlines()]
assert len(set(all_cells))==len(all_cells)==576
