import random, string
from pathlib import Path
L=Path(__file__).resolve().parent
out=L/'random'/'external'
out.mkdir(parents=True,exist_ok=True)
cells=[]; index=[]
for w in (8,32,64,65,128):
 rng=random.Random(1100+w)
 def token(n): return ''.join(rng.choices(string.ascii_lowercase,k=n))
 words=[token(w) for _ in range(128)]
 assert len(set(words))==128
 for size in (768,8192):
  for group,hits in [('miss',0),('uniform',1),('multi',4)]:
   case=f'{group}-{size}-{w}'
   docs=[]
   for row in range(128):
    n=size+rng.randrange(-100,101)
    doc=token(n)
    starts=sorted(rng.sample(range(n-hits*(w-1)),hits))
    for j,x in enumerate(starts):
     start=x+j*(w-1)
     doc=doc[:start]+rng.choice(words)+doc[start+w:]
    docs.append(doc)
   (out/f'{case}.docs').write_text('\n'.join(docs)+'\n')
   (out/f'{case}.rules').write_text('\n'.join(words)+'\n')
   index.append(f'{case}\tliteral\t{len(docs)}\t{len(words)}')
   for api in ('is_match','find_any'): cells.append(f'external/{case}/batch_{api}')
(out/'index.tsv').write_text('\n'.join(index)+'\n')
(L/'random.cells').write_text('\n'.join(cells)+'\n')
