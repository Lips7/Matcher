import random
from pathlib import Path
p=Path(__file__).parent.resolve()
out=p/'controls'/'external'; out.mkdir(parents=True,exist_ok=True)
rows=[]; cells=[]
for base in [p.parents[1]/'flow/data/external',p.parents[1]/'flow/confirm-log/work/data/external',p.parent/'scope-log/ordinary/external',p/'data/external']:
    for row in (base/'index.tsv').read_text().splitlines():
        name,kind,*counts=row.split('\t')
        if kind not in ('expression','mixed'):continue
        for suffix in ['.rules','.docs']:
            path=out/(name+suffix)
            if not path.exists():path.symlink_to(base/(name+suffix))
        rows.append(row)
        cells.append(f'external/{name}/is_match')
random.Random(8034).shuffle(cells)
(out/'index.tsv').write_text('\n'.join(rows)+'\n')
(p/'controls.txt').write_text('\n'.join(cells)+'\n')
