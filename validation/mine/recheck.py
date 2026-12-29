"""Recheck every two-clock loss against a new control. Retain neighbors for context."""
from pathlib import Path
import sys, os
import random
from check import load,n
base=Path(__file__).resolve().parent
for g in sys.argv[1:]:
    sample=os.environ.get('SAMPLE','end')
    label='repeat' if sample=='end' else 'check'
    cells,drift=load(g,sample)
    keys=[k for k,v in cells.items() if n.direction(v,drift)>0]
    if not keys:
        continue
    choices={k.rsplit('/',1)[0] for k in keys}
    selected=[k for k in cells if k.rsplit('/',1)[0] in choices]
    if g=='core-eval':
        selected += [k for k in cells if '-literal-' in k and k.endswith('/is_match')]
    if g=='cross-eval':
        selected += [k for k in cells if 'long-mid-' in k]
    selected=list(dict.fromkeys(selected))
    random.Random(1738).shuffle(selected)
    print(g,len(keys),len(selected))
    (base/'plans'/f'{g}-{label}.txt').write_text('\n'.join(selected)+'\n')
