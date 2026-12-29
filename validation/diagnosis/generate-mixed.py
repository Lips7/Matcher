from pathlib import Path
from random import Random
import sys,shutil,re
sys.path.insert(0,'../../axiom/review')
from short_terms import terms,normal
p=Path('mixture/external'); p.mkdir(parents=True,exist_ok=True)
r=Path('../../rethink/mine/compounds/external')
western=Path('../../flow/data/external')
def getkeys(f,ascii_first):
 words=list(dict.fromkeys(normal(w) for rule in f.read_text().splitlines() for w in terms(rule)))
 return [w for w in words if 4<=len(w.encode())<=64 and w[0].isascii()==ascii_first and normal(w)==w and not any(c in w for c in '|~{}&\\')]
english=getkeys(western/'en-medium-mixed.rules',True)
english+=getkeys(western/'de-medium-mixed.rules',True)
english=list(dict.fromkeys(english))
print('ASCII pool size',len(english))
rnd=Random(92921)
cases=[];cells=[]
for tag in ('tail','head'):
 for lang in ('ko','ja','zh','ru'):
  target=f'{lang}-medium-{tag}512'
  keys=getkeys(r/(target+'.rules'),False)
  print(lang,tag,len(keys))
  assert len(keys)>=383
  for n in [1,38,96,192,288]:
   case=f'{lang}-medium-{tag}n{n:03d}'
   words=keys[:384-n]+english[:n]
   assert len(set(words))==384
   rnd.shuffle(words)
   # No counted alternatives. Both scopes require a shared expression scan.
   rows=[(r'\b'+w+r'\b' if i%4<2 else w+'{2,}') for i,w in enumerate(words)]
   (p/(case+'.rules')).write_text('\n'.join(rows)+'\n')
   shutil.copy(r/(target+'.docs'),p/(case+'.docs'))
   cases.append('\t'.join([case,'mixed','75','384']))
   cells+=['external/'+case+'/'+api for api in ['find_all_into','is_match']]
rnd.shuffle(cells)
(p/'index.tsv').write_text('\n'.join(cases)+'\n')
Path('plans/mixture.txt').write_text('\n'.join(cells)+'\n')
