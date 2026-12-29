"""Re-estimate cost after excluding entire paired blocks with a large wall/CPU gap."""
import csv
import math
import statistics
from collections import defaultdict
from report import root, n


def load(panel,variant):
    path = root/'runs'/f'{panel}-{variant}.tsv'
    cells = n.read(path)
    blocks=defaultdict(list)
    with path.open() as f:
        for r in csv.DictReader(f,delimiter='\t'):
            blocks[r['cell'],r['pair'],r['block']].append((int(r['side']),int(r['cpu_ns']),int(r['wall_ns'])))
    pairs=defaultdict(list)
    kept=0
    for (key,pair,_),rows in blocks.items():
        if any(wall > 1.15 * cpu for _,cpu,wall in rows):
            continue
        kept+=1
        costs=[]
        for column in (1,2):
            a,b=(sum(r[column] for r in rows if r[0]==side) for side in (0,1))
            costs.append(math.log(b/a))
        pairs[key,pair].append(costs)
    filtered=defaultdict(list)
    for (key,_),values in pairs.items():
        if len(values)>=2:
            filtered[key].append(tuple(map(statistics.median,zip(*values))))
    same={k:filtered[k] for k,v in cells.items() if len(filtered[k])==len(v)}
    def costs(c):
        if not c:
            return '       -        -'
        _,_,cpu,wall,_,_=n.summarize(c,(0,0))
        return f'{cpu:+8.2%} {wall:+8.2%}'
    before=costs({k:cells[k] for k in same})
    print(f'{panel:18} {variant:14} {kept:5}/{len(blocks):4} {len(same):4}/{len(cells):3} {before} {costs(same)}')


print('Within the same eligible cells, compare full / filtered by wall time <= 1.15 x CPU for all four slots.')
print('Requires at least two surviving blocks per worker pair. This is a sensitivity check only.')
print('panel              variant          blocks     cells    fullCPU     wall cleanCPU     wall')
for line in (root/'results/labels').read_text().splitlines():
    _,panel,variant,*_=line.split()
    if variant in ('dispatch','vs-veto','veto','aa','vs-aliased-aa'):
        load(panel,variant)
