"""Falsify dictionary-only gating using unchanged scalar frequencies and text width."""
import os,random,csv
from pathlib import Path
here=Path(__file__).resolve().parent
out=here.parent/'perturb'/'external'
out.mkdir(exist_ok=True,parents=True)
D=Path(os.environ['MATCHER_BENCH_DATA'])/'external'
rand=random.Random(717)
sources=sorted({k.split('/')[1] for panel in ['initialfull','otherfull'] for k in (here/'plans'/f'{panel}.txt').read_text().splitlines() if '-medium-' in k})
rows=[]
def emit(case,words,docs):
 assert len(words)==len(set(words))
 (out/f'{case}.docs').write_text(''.join(t+'\n' for t in docs))
 (out/f'{case}.rules').write_text(''.join(t+'\n' for t in words))
 rows.append(f'{case}\tliteral\t{len(docs)}\t{len(words)}\n')
def shuffle(t):
 a=list(t);rand.shuffle(a);return ''.join(a)
for case in sources:
 words=(D/f'{case}.rules').read_text().splitlines()
 docs=(D/f'{case}.docs').read_text().splitlines()
 emit(case+'-plain',words,docs)
 emit(case+'-shuffle',words,[shuffle(t) for t in docs])
for lang in ['ru','el','ar','he']:
 heads=(D/f'{lang}-medium-head256.rules').read_text().splitlines()
 tails=(D/f'{lang}-medium-tail256.rules').read_text().splitlines()
 docs=(D/f'{lang}-medium-head256.docs').read_text().splitlines()
 rand.shuffle(heads);rand.shuffle(tails)
 for n in [64,128,192]:
  words=list(dict.fromkeys(heads[:n]+tails))[:256]
  assert len(words)==256
  emit(f'{lang}-medium-mix{n}',words,docs)
(out/'index.tsv').write_text(''.join(rows))
cells=['external/'+r.split('\t')[0]+'/find_all_into\n' for r in rows]
rand.shuffle(cells)
(here/'plans'/'perturb.txt').write_text(''.join(cells))
