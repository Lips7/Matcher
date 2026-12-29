"""Compare Callgrind per-pass deltas and verify proof fingerprints."""
from pathlib import Path
import re
root=Path(__file__).resolve().parent
cells=[line.strip() for line in (root/'cells').read_text().splitlines() if line.strip()]
events=('Ir','Dr','Dw','I1mr','D1mr','D1mw','ILmr','DLmr','DLmw','Bc','Bcm','Bi','Bim')
proofs={}

def totals(stem):
    lines=(root/(stem+'.data')).read_text().splitlines()
    row=next(line for line in lines if line.startswith('summary:'))
    return tuple(map(int,row.split()[1:]))

def proof(stem):
    lines=(root/(stem+'.out')).read_text().splitlines()
    rows=[line for line in lines if re.fullmatch(r'\d+ [0-9a-f]{16}',line)]
    if len(rows)!=1:
        raise ValueError(f'{stem}: expected exactly one verified proof, got {rows}')
    return rows[0]

def per_pass(cell,side):
    name=cell.replace('/','-')
    a=totals(f'{name}-{side}-10')
    b=totals(f'{name}-{side}-30')
    proofs[(cell,side,10)]=proof(f'{name}-{side}-10')
    proofs[(cell,side,30)]=proof(f'{name}-{side}-30')
    if proofs[(cell,side,10)] != proofs[(cell,side,30)]:
        raise ValueError(f'{cell} {side}: proof changed between repetition counts')
    return tuple((y-x)/20 for x,y in zip(a,b))

print('cell\tbase\tcandidate\tevent\tbase_per_pass\tcandidate_per_pass\tdelta')
for cell in cells:
    if cell.startswith('external/en-'):
        base,candidate='on-oldavx','on-avxproof'
    else:
        base,candidate='on-stack6','on-edges8'
    b=per_pass(cell,base); c=per_pass(cell,candidate)
    for event,x,y in zip(events,b,c):
        print(f'{cell}\t{base}\t{candidate}\t{event}\t{x:.2f}\t{y:.2f}\t{y-x:+.2f}')
    p={proofs[(cell,s,n)] for s in (base,candidate) for n in (10,30)}
    if len(p)!=1:
        raise ValueError(f'{cell}: proof differs across builds or repetition counts: {sorted(p)}')
print(f'proofs_equal={len(cells)} all_cells_reps=10,30')
for (cell,side,reps),value in sorted(proofs.items()):
    print(f'proof\t{cell}\t{side}\t{reps}\t{value}')
