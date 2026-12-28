import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[2]))
from check import root,load,emit
import csv
target=set()
for r in csv.DictReader(open(root/'results/explain/key-ids.tsv'),delimiter='\t'):
    if int(r['compiler.Group> as core'])>0:target.add('/'.join(r[k] for k in ('suite','case','query')))
for arm in ('char-tail','dispatch'):
    external=[]
    print(arm)
    for p in ('flags','singles','batch','fresh','confirm','hold','rules'):
        if '--pilot' in sys.argv:
            trial=root/'runs'/f'{p}-tail-cross-{arm}.log'
            if not trial.is_file() or len(trial.read_text().splitlines())<=len((root/'plans'/f'{p}-tail-cross.txt').read_text().splitlines()):continue
        cells,d=load(p+'-tail-cross',arm)
        rows=[(k,v,d) for k,v in cells.items()]
        emit(p,rows)
        if p in ('flags','singles','batch'):
            emit(p+' with iterator',[r for r in rows if r[0] in target])
            emit(p+' without iterator',[r for r in rows if r[0] not in target])
        elif p!='rules':
            external+=rows
    emit('external',external)
