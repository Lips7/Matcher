from pathlib import Path
import random
D=Path(__file__).resolve().parent
changed={(D/f'plans/{name}.txt').read_text() for name in ['natural-s','natural-ko-s']}
exclude={line for txt in changed for line in txt.splitlines()}
control=[]
for p in ['natural-other','natural-cjk']:
 for cell in (D.parent/f'main/plans/{p}.txt').read_text().splitlines():
  if cell not in exclude and '-short-' in cell:control.append(cell)
assert len(control)==len(set(control))==132
random.Random(19488).shuffle(control)
(D/'plans/natural-control-s.txt').write_text('\n'.join(control)+'\n')
