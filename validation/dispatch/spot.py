from pathlib import Path
import csv,random
D=Path(__file__).resolve().parent
H=D.parent
target=set()
for r in csv.DictReader(open(H/'results/explain/key-ids.tsv'),delimiter='\t'):
 if int(r['compiler.Group> as core'])>0:target.add('/'.join(r[k] for k in ('suite','case','query')))
cells=[s for s in (D/'prior-repeats.txt').read_text().splitlines() if s in target]
assert len(cells)==28
cells.extend(r.split()[2] for r in (D/'summary.txt').read_text().splitlines() if r.startswith(('higher singles ','higher batch ')))
assert len(cells)==len(set(cells))==37
random.Random(2001).shuffle(cells)
(D/'spot.txt').write_text('\n'.join(cells)+'\n')
