"""Use each unseen language's exact-case training words for both expression scopes."""
from pathlib import Path
from hashlib import sha256
from collections import defaultdict,Counter
import random
D=Path(__file__).resolve().parent
src=D.parent/'main/unseen/data/external'
out=D/'language/external';out.mkdir(parents=True,exist_ok=True)
keys=dict(l.split('\t',1) for l in (D/'tree/matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if l)
norm=lambda x: ''.join(keys.get(c,c) for c in x)
plans=defaultdict(list); output=[];checks=[]
def put(name,b):
 (out/name).write_bytes(b)
 checks.append(sha256(b).hexdigest()+'  '+name)
for row in (src/'index.tsv').read_text().splitlines():
 case,_,rows,count=row.split('\t')
 lang,size,band=case.split('-')
 if lang not in {'bg','uk','hy'}:continue
 words=(src/f'{case}.rules').read_text().splitlines()
 n=len(words)
 verbs=[0,1,2,3]*(n//4)
 random.Random(24416+n).shuffle(verbs)
 rules=[]
 for i,x in enumerate(words):
  j=(193*i+31)%n
  while norm(x)==norm(words[j]):j=(j+1)%n
  k=(41*i+17)%n
  while norm(words[k]) in (norm(x),norm(words[j])):k=(k+1)%n
  y,z=words[j],words[k]
  rules.append((rf'\b{x}\b',x+'|'+y+'&'+z,x+'~'+y,x+'{2,}')[verbs[i]])
 if size=='short':
  print(case, 'changed',sum(norm(r)!=r for r in rules[::2]),'of',len(rules[::2]),'raw operator counts',sorted(Counter(verbs[::2]).items()))
 put(case+'.docs',(src/(case+'.docs')).read_bytes())
 put(case+'.rules', ('\n'.join(rules)+'\n').encode())
 output.append(f'{case}\tmixed\t{rows}\t{count}')
 for op in ['is_match','find','match_ids_into','find_all_into']:
  plans['language-s'].append(f'external/{case}/{op}')
  plans['language-b'].append(f'external/{case}/batch_{op.removesuffix("_into")}')
 if size=='short':plans['language-build'].append(f'external/{case}/build')
put('index.tsv', ('\n'.join(output)+'\n').encode())
(D/'language.sha256').write_text('\n'.join(checks)+'\n')
for panel,p in sorted(plans.items()):
 random.Random(32668).shuffle(p)
 (D/f'plans/{panel}.txt').write_text('\n'.join(p)+'\n')
 print(panel,len(p))
