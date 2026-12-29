from pathlib import Path
import random
out=Path('data/external')
flow=Path('/workspace/scratch/flow/data/external')
def rows(path):return Path(path).read_text().splitlines()
def write(path,lines):Path(path).write_text('\n'.join(lines)+'\n')
def read(root,base):return rows(root/(base+'.rules')), rows(root/(base+'.docs'))
manifest=rows(out/'index.tsv')
plans={'ordinary':[],'mixed':[]}
def add(case,rules,docs,panel):
 write(out/(case+'.rules'),rules);write(out/(case+'.docs'),docs)
 manifest.append(f'{case}\tliteral\t{len(docs)}\t{len(rules)}')
 plans[panel].extend(f'external/{case}/{api}' for api in ('is_match','find','match_ids_into','find_all_into'))
for length in ['short','medium','long']:
 for lang in ['en','de']:
  for freq in ['frequent','midrank','infrequent']:
   name=f'{lang}-{length}-{freq}';rules,docs=read(flow,name)
   add(f'{lang}-{freq}-{length}',rules,docs,'ordinary')
 e,english=read(flow,f'en-{length}-frequent')
 for lang in ['zh','ja','ru']:
  for freq in ['common','rare']:
   w,docs=read(out,f'{lang}-{freq}-{length}')
   mixed=[]
   for i,(a,b) in enumerate(zip(english,docs)):
    mixed.append(a+' '+b if i%2==0 else b+' '+a)
   add(f'{lang}{freq}-mixed-{length}',w,mixed,'mixed')
   if freq=='common':
    add(f'{lang}-dual-{length}',w+e,mixed,'mixed')
    add(f'{lang}-split-{length}',w+e,[s for pair in zip(docs,english) for s in pair],'mixed')
    add(f'{lang}-reverse-{length}',e,docs,'mixed')
rng=random.Random(9841)
for panel,cells in plans.items():
 rng.shuffle(cells);write(panel+'.txt',cells)
write(out/'index.tsv',list(dict.fromkeys(manifest)))
