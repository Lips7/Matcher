"""Create independently paired mixed-expression sets retaining exact case."""
from pathlib import Path
from hashlib import sha256
from collections import Counter,defaultdict
from random import Random
import unicodedata
S=Path('/workspace/scratch')
D=Path(__file__).resolve().parent
out=D/'novel/external'
out.mkdir(parents=True,exist_ok=True)
keys=dict(l.split('\t',1) for l in (D/'tree/matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if l)
fold=lambda w: ''.join(keys.get(c,c) for c in w)
rnd=Random(129343)
index=[];checks=[];plans=defaultdict(list)
def put(label,data):
 (out/label).write_bytes(data)
 checks.append(sha256(data).hexdigest()+'  '+label)
def cases(panel,case):
 for op in ['is_match','find','match_ids_into','find_all_into']:
  plans[panel+'-s'].append(f'external/{case}/{op}')
  plans[panel+'-b'].append(f'external/{case}/batch_{op.removesuffix("_into")}')
 if '-short-' in case:plans[panel+'-build'].append(f'external/{case}/build')
for lang in ['de','en','el','ru','it','fr','nl','es','sv','pt','ro']:
 if lang in ('el','ru'):root=S/'rethink/third';identifier='common'
 else:
  identifier='large'
  if lang in ('de','en','es'):root=S/'flow'
  elif lang in ('fr','nl','it'):root=S/'flow/confirm-log/work'
  else:root=S/'horizon/hold'
 train=next((root/'inputs').glob(lang+'_*train.conllu'))
 c=Counter()
 for l in train.open():
  if not l[0].isdigit():continue
  num,word,*_=l.split('\t')
  if num.isdigit() and 2<=len(word)<=12 and all(unicodedata.category(ch)[0] in 'LM' for ch in word):
   c[word]+=1
 seen=set();words=[]
 for w in sorted(c,key=lambda w:(-c[w],sha256(w.encode()).digest())):
  key=fold(w)
  if key not in seen:
   seen.add(key);words.append(w)
  if len(words)>=2048:break
 assert len(words)>=1024
 for n in [24,128,512]:
  rules=[]
  for i in range(n):
   # Fold distinct partners; distribute guards, vetoes, positive choices and counts equally between both scopes.
   x=words[i]
   y=words[n+((i*113+7)%n)]
   z=words[(i+5)%n]
   rules.append((rf'\b{x}\b',x+'~'+y,x+'|'+z+'&'+y,x+'{2,}')[i//2%4])
  for size in ['short','medium','long']:
   k=f'{lang}-{size}-case{n}'
   docs=(root/f'data/external/{lang}-{size}-{identifier}.docs')
   if lang in ('el','ru'):docs=root/f'data/external/{lang}-common-{size}.docs'
   b=docs.read_bytes()
   put(k+'.docs',b)
   put(k+'.rules', ('\n'.join(rules)+'\n').encode())
   index.append(f'{k}\tmixed\t{len(b.splitlines())}\t{n}')
   cases('novel' if lang in ['de','en','el','ru'] else 'novel-hold',k)
put('index.tsv', ('\n'.join(index)+'\n').encode())
(D/'novel.sha256').write_text('\n'.join(checks)+'\n')
for l in (S/'rethink/mine/compounds/external/index.tsv').read_text().splitlines():
 k=l.split()[0]
 if k.startswith('ko-') and k.endswith(('tail512','head2048','tail2048')):cases('natural-ko',k)
for panel,p in sorted(plans.items()):
 rnd.shuffle(p)
 (D/f'plans/{panel}.txt').write_text('\n'.join(p)+'\n')
 print(panel,len(p))
