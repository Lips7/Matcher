from pathlib import Path
import random
from collections import Counter
root=Path('data/external')
def gate(p):
 words=sorted(p.read_bytes().splitlines())
 freq=Counter();bucket=Counter();chosen=[]
 def row(x):return ((x*(0x9e3779b9<<8))&0xffffffff)>>19
 def windows(word):return [int.from_bytes(word[i:i+4],'little') for i in range(len(word)-3)]
 for w in words:
  for x in windows(w):freq[row(x)]+=1;freq[row(x>>8)]+=1
 for w in words:
  x=min(windows(w),key=lambda x:(freq[row(x)]+freq[row(x>>8)])*(1+bucket[row(x)]))
  bucket[row(x)]+=1;chosen.append(x)
 initial=words[0][0];same=len({w[0] for w in words})==1
 repeated=sum(x.to_bytes(4,'little').count(initial)>=2 for x in chosen)
 return len(words),int(same),repeated,int(same and len(words)>64),int(repeated==len(words))
def read(path):return path.read_text().splitlines()
def write(path,rows):path.write_text('\n'.join(rows)+'\n')
summary=['dictionary\tterms\tshared_lead\trepeated\tv2_reject\tspan_reject']
for f in sorted(root.glob('??-*-short.rules')):
 if f.stem.split('-')[1] in ['common','mid','rare']:summary.append('\t'.join(map(str,[f.stem[:-6],*gate(f)])))
for f in sorted(Path('/workspace/scratch/flow/dense-inputs/external').glob('*-*-short.rules')):
 if f.stem.split('-')[0] in ['arabic','greek','hebrew']:summary.append('\t'.join(map(str,[f.stem[:-6],*gate(f)])))
write(Path('span-gate.tsv'),summary)
cases=sorted({c.split('/')[1] for p in ['real','mixed','ascii'] for c in read(Path(p+'.txt')) if p!='mixed' or '-mixed-' in c})
stats=['case\trows\tnon_ascii_lead\tnon_ascii_within_first_64\tdelta']
for name in cases:
 texts=(root/(name+'.docs')).read_bytes().splitlines()
 n=sum(not b[:1].isascii() for b in texts)
 p=sum(not b[:64].isascii() for b in texts)
 stats.append(f'{name}\t{len(texts)}\t{n}\t{p}\t{p-n}')
write(Path('span-prefix.tsv'),stats)
extra=[];plans=[]
for lang in ['zh','ja','ko','ru']:
 for size in (32,96):
  for which in ('medium','long'):
   name=f'{lang}-{"common" if size==32 else "rare"}-{which}'
   docs=read(root/(name+'.docs'))
   words=read(root/(name+'.rules'))
   prefix=[' ', '12: ', '“ ', 'https://example.org/test/ ', ' '*63,' '*64]
   data=[prefix[i%len(prefix)] + t for i,t in enumerate(docs)]
   label=f'{lang}-prefix{size}-{which}'
   write(root/(label+'.rules'),words);write(root/(label+'.docs'),data)
   extra.append(f'{label}\tliteral\t{len(data)}\t{size}')
   plans.extend(f'external/{label}/{api}' for api in ['is_match','find','match_ids_into','find_all_into'])
write(root/'index.tsv',list(dict.fromkeys(read(root/'index.tsv')+extra)))
rng=random.Random(10939)
rng.shuffle(plans);write(Path('prefix.txt'),plans)
write(Path('scriptspan.txt'),[c for c in read(Path('scripts.txt')) if 'hebrew-' in c])
write(Path('naturalspan.txt'),[c for c in read(Path('real.txt')) if c.split('/')[1][:2] in {'ja','zh','ko','ru'} and c.split('/')[-1] in ('is_match','find_all_into')])
