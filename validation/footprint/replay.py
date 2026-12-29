"""The same real texts and dictionary, grouped or cycled, four times in each case."""
import os,random
from pathlib import Path
here=Path(__file__).resolve().parent
out=here.parent/'replay'/'external'
out.mkdir(exist_ok=True,parents=True)
D=Path(os.environ['MATCHER_BENCH_DATA'])/'external'
rows=[]
for lang,variant in [('ru','head'),('ru','tail'),('el','head'),('hi','head'),('hi','tail')]:
 for size in ['medium','long']:
    src=f'{lang}-{size}-{variant}2048'
    rules=(D/f'{src}.rules').read_text()
    docs=(D/f'{src}.docs').read_text().splitlines()
    for mode,v in [('cycle',docs*4),('group',[d for d in docs for _ in range(4)])]:
        case=src+'-'+mode
        (out/f'{case}.docs').write_text(''.join(t+'\n' for t in v))
        (out/f'{case}.rules').write_text(rules)
        rows.append(f'{case}\tliteral\t{len(v)}\t2048\n')
(out/'index.tsv').write_text(''.join(rows))
cells=['external/'+r.split('\t')[0]+'/find_all_into\n' for r in rows]
random.Random(717).shuffle(cells)
(here/'plans'/'replay.txt').write_text(''.join(cells))
