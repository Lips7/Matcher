from pathlib import Path
from collections import Counter,defaultdict
import csv,re
base=Path('/workspace/scratch')
d=base/'rethink/mine/compounds/external'
norm=dict(l.split('\t') for l in Path('source/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
fold=str.maketrans(norm)
act={r['case']:r for r in csv.DictReader((base/'ongoing/diagnosis/notes/final-activation.txt').open(),delimiter=' ')}
for name,route in act.items():
 lang,band,size=name.split('-',2)
 if not route['index'].startswith('prefix') or route['plan']!='stable' or band!='medium':continue
 rules=(d/(name+'.rules')).read_text().splitlines()
 keys={re.sub(r'\{[0-9,]+\}$','',t).replace(r'\b','').translate(fold) for r in rules for t in re.split('[~&|]',r)}
 letters=set(''.join(keys))
 assert all(not c.isascii() for c in letters) and not letters.intersection(norm)
 trigger={c:v for c,v in norm.items() if not letters.isdisjoint(v)}
 leads={c.encode()[0] for c in trigger}
 pairs={c.encode()[:2] for c in trigger}
 documents=(d/(name+'.docs')).read_text().splitlines()
 src=''.join(documents)

 aliases=Counter()
 for c,v in trigger.items():
  aliases['single' if len(v)==1 else 'many']+=1
  if len(v)==1 and len(c.encode())==3:aliases['three']+=1
  if len(v)>1:
   targets=[k for k in keys if k in v or any(k.endswith(v[:i]) or k.startswith(v[-i:]) or v in k for i in range(1,len(v)+1))]
   aliases['potential']+=int(bool(targets))
 import math
 a=Counter(v for c,v in trigger.items() if len(v)==1)
 combos=[math.prod((1+a[c]) for c in k) for k in keys]
 pairs={k[:2] for k in keys}
 print(lang,size,aliases,'expand',sum(combos),max(combos),'prefix2',len(pairs),sum(math.prod((1+a[c]) for c in k) for k in pairs))

