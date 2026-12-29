from collections import Counter
from pathlib import Path
from random import Random
import sys
novel, ordinary = map(Path,sys.argv[1:3])
for group,data in [('novel',novel), ('rules',ordinary)]:
 for shape in ['short','medium']:
    ids=[s.split()[0] for s in (data/'external/index.tsv').read_text().splitlines() if f'-{shape}-' in s]
    cells=[f'external/{name}/batch_{a}' for name in ids for a in ('find','match_ids','find_all')]
    lengths=[len(line) for i in ids for line in (data/'external'/(i+'.docs')).read_bytes().splitlines()]
    print(group,shape,len(ids),len(lengths),min(lengths),max(lengths),sum(n<128 for n in lengths),sum(n<384 for n in lengths))
    if shape=='medium':
        Random(788).shuffle(cells)
        Path(group+'-'+shape+'-all.txt').write_text('\n'.join(cells)+'\n')
