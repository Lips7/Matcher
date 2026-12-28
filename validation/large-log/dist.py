from pathlib import Path
from random import Random
root=Path(__file__).resolve().parent
fs=root/'density'/'external';fs.mkdir(parents=True,exist_ok=True)
rng=Random(2177)
manifest=[];plans=[]
def add(name,rules,docs):
 manifest.append(f'{name}\tliteral\t{len(docs)}\t{len(rules)}')
 plans.append(f'external/{name}/find_all_into')
 for suffix,lines in [('docs',docs),('rules',rules)]:
  (fs/f'{name}.{suffix}').write_text('\n'.join(lines)+'\n')
en=Path('/workspace/scratch/flow/data/external/en-long-large.docs').read_text().splitlines()
rules=Path('/workspace/scratch/flow/data/external/en-long-large.rules').read_text().splitlines()
for count in [8,32,64,128,512]:
 words=rules[:count]
 for n in [128,256,512,2048,3800]:
  add(f'doc-{count}-{n}',words,[s[:n] for s in en])
  prefix=' '.join(words)+' '
  add(f'prefix-{count}-{n}',words,[(prefix+s)[:n] for s in en])
  add(f'miss-{count}-{n}',words,[s[:n].upper() for s in en])
for count in [8,32,128,1024]:
 words=['a','b','c','d','e']+rules[:count-5]
 for n in [128,256,512,2048,3800]:
  add(f'many-{count}-{n}',words,[s[:n] for s in en])
  prefix=' '.join(words)+' '
  add(f'all-{count}-{n}',words,[(prefix+s)[:n] for s in en])
for count in [16,256,4096]:
 words=['Aa','Ba','Ca','Da']+rules[:count-4]
 for n in [128,256,512,2048,3800]:
  add(f'none-{count}-{n}',words,[s[:n].upper() for s in en])
rng.shuffle(plans)
(fs/'index.tsv').write_text('\n'.join(manifest)+'\n')
(root/'density.txt').write_text('\n'.join(plans)+'\n')
