from pathlib import Path
import random
root=Path(__file__).resolve().parent
fs=root/'reflow'/'external';fs.mkdir(parents=True,exist_ok=True)
rng=random.Random(9913)
def rows(path):return Path(path).read_text().splitlines()
def data(k):return rows('/workspace/scratch/recover-panel/target/bench-data/'+k+'.txt')
def chunks(src,n):
 out=[]
 for x in src:
  bs=x.encode()
  while len(bs)>=n:
   j=n
   while j and j<len(bs) and bs[j]&192==128:j-=1
   out.append(bs[:j].decode())
   bs=bs[j:]
 return out[:max(32,32768//n)]
manifest=[];plans=[]
def add(lang,rules,src,sizes):
 for size in sizes:
  name=f'{lang}-{len(rules)}-{size}'
  docs=chunks(src,size)
  if not docs:continue
  manifest.append(f'{name}\tliteral\t{len(docs)}\t{len(rules)}')
  plans.append(f'external/{name}/find_all_into')
  for suffix,lines in [('docs',docs),('rules',rules)]:
   (fs/f'{name}.{suffix}').write_text('\n'.join(lines)+'\n')
lengths=[128,192,256,384,512,768,1024,1536,2048,3072]
for lang in ['en','de','es']:
 p='/workspace/scratch/flow/data/external/'+lang+'-long-large.'
 rules=rows(p+'rules');texts=rows(p+'docs')
 for n in (512,2048,4096):
  add(lang,rules[:n],texts,lengths if n==4096 else [256,512,1536])
 add(lang+'rare',rules[2048:],texts,[256,512,1536])
for n in (4096,16384):
 add('pinned',data(f'en-{n}'),data('dev/en-long'),lengths)
en=data('dev/en-long');zh=data('dev/zh-long')
mixed=[' '.join(a[i:i+24]+' '+b[i:i+24] for i in range(0,min(len(a),len(b)),24)) for a,b in zip(en,zh)]
for n in (1024,4096):add('mixed',data(f'en-{n}')+data(f'zh-{n}'),mixed,lengths)
for n in (1024,4096):add('zh',data(f'zh-{n}'),zh,[256,512,1536])
rng.shuffle(plans)
(fs/'index.tsv').write_text('\n'.join(manifest)+'\n')
(root/'reflow.txt').write_text('\n'.join(plans)+'\n')
