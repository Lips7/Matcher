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
 if route['plan']!='stable' or band!='medium':continue
 rules=(d/(name+'.rules')).read_text().splitlines()
 keys={re.sub(r'\{[0-9,]+\}$','',t).replace(r'\b','').translate(fold) for r in rules for t in re.split('[~&|]',r)}
 letters=set(''.join(keys))
 assert all(not c.isascii() for c in letters) and not letters.intersection(norm)
 trigger={c:v for c,v in norm.items() if not letters.isdisjoint(v)}
 leads={c.encode()[0] for c in trigger}
 pairs={c.encode()[:2] for c in trigger}
 documents=(d/(name+'.docs')).read_text().splitlines()
 src=''.join(documents)
 print(name[0:2],size,route['index'],len(keys),len(letters),len(trigger),','.join(hex(x)[2:] for x in sorted(leads)),len(pairs),
   sum(c.encode()[0] in leads for c in src),sum(c.encode()[:2] in pairs for c in src),sum(c in trigger for c in src),
   any(r'\b' in r for r in rules[1::2]))

