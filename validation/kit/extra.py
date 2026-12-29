"""Build deterministic expression fixtures without external data."""
import sys
import random
from pathlib import Path
root=Path(sys.argv[1]); (root/'plans').mkdir(parents=True,exist_ok=True)
data=root/'data'/'external'; data.mkdir(parents=True,exist_ok=True)
cases=[]
for code,letters in [('en','abcdefghijklmnopqrstuvwxyz'),('mix','abcdeéüλγφжзлمنع深圳山河海空🌎🌱🍋🚲'),('ru','абвгдеёжзийклмнопрстуфхцчшщъыьэюя')]:
 for n in [32,256]:
  rand=random.Random(f'{code}-{n}')
  def term():
   return ''.join(rand.choice(letters) for _ in range(4+rand.randrange(4)))
  words=[]
  while len(words)<n*2:
   w=term()
   if w not in words:words.append(w)
  for load in ['repeat','spread','miss']:
   casesize='medium'
   docs=[]
   rules=[]
   for i in range(n):
    w,z=words[i*2:i*2+2]
    rule=[w+'{2,}',w+'{2,}',w+'~'+z,w+'&'+z,w+'|'+z+'{2,}',w+'{1,3}',r'\b'+w+r'\b',w+'|'+z+'~'+words[0]][i%8]
    rules.append(rule)
   for row in range(12):
    entries=words[:16] if load=='repeat' else words
    tokens=[term() if load=='miss' or rand.randrange(9)==0 else rand.choice(entries) for _ in range(120)]
    docs.append(' '.join(w.upper() if rand.randrange(6)==0 else w for w in tokens))
   key=f'{code}-{casesize}-{load}{n}'
   cases.append((key,'mixed',len(docs),len(rules)))
   for ext,lines in [('rules',rules),('docs',docs)]:
    (data/f'{key}.{ext}').write_text('\n'.join(lines)+'\n')
(data/'index.tsv').write_text(''.join('\t'.join(map(str,x))+'\n' for x in cases))
cells=[f'external/{k}/{api}' for k,*_ in cases for api in ['find','match_ids_into','find_all_into','is_match']]
random.Random(720).shuffle(cells)
(root/'plans'/'extra.txt').write_text('\n'.join(cells)+'\n')

# Add unchanged, late-edit and frequent-edit controls.
keys=[]
for script,fill in [('mixed','ЖΡÇx α🪐生Λχ北語🙂'),('han','波光岩雲谷北氣海石心雨'),('outside','aZbC🙂🙂')]:
 for load in ['clean','late','frequent']:
  names=[f'xyz{n}' if script!='han' else '山'*2+chr(0x4f80+n) for n in range(16)]
  rules=[]
  for n,key in enumerate(names):
   rules.extend([key+'~山海',key+'|月日{2,}'])
  docs=[]
  for i in range(8):
   row=(fill+' ')*(190+i)
   if load=='late':row+='㍿'
   if load=='frequent':row=('㍿'+fill+' ')*(170+i)
   docs.append(row+' '+names[i]+' '+names[i])
  key=f'{script}-long-{load}'
  for ext,lines in [('rules',rules),('docs',docs)]:
   (data/f'{key}.{ext}').write_text('\n'.join(lines)+'\n')
  keys.append(key)
with (data/'index.tsv').open('a') as f:
 for k in keys:f.write(f'{k}\tmixed\t8\t32\n')
cells=[f'external/{k}/{api}' for k in keys for api in ['find','match_ids_into','find_all_into','is_match']]
random.Random(600).shuffle(cells)
(root/'plans'/'extra-edges.txt').write_text('\n'.join(cells)+'\n')
