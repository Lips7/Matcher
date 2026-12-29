"""Inspect prior natural documents and views11 unit costs. No timing or builds."""
from pathlib import Path
from collections import Counter,defaultdict
from statistics import median
import csv,re

base=Path('/workspace/scratch')
d=base/'rethink/mine/compounds/external'
norm=dict(l.split('\t') for l in Path('source/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
fold=str.maketrans(norm)
act={r['case']:r for r in csv.DictReader((base/'ongoing/diagnosis/notes/final-activation.txt').open(),delimiter=' ')}
coverage=defaultdict(Counter)
affected={}
for origin,route in act.items():
 lang,_,size=origin.split('-',2)
 if not (route['plan']=='stable' and route['index']=='leads'):continue
 src_rules=(d/(origin+'.rules')).read_bytes()
 keys={re.sub(r'\{[0-9,]+\}$','',t).replace(r'\b','').translate(fold) for r in src_rules.decode().splitlines() for t in re.split('[~&|]',r)}
 letters=set(''.join(keys))
 assert all(not c.isascii() for c in letters) and not letters.intersection(norm)
 leads={k.encode()[0] for k in keys}
 assert len(leads)<=3
 for band in ('short','medium','long'):
  name=f'{lang}-{band}-{size}'
  assert src_rules==(d/(name+'.rules')).read_bytes()
  documents=(d/(name+'.docs')).read_text().splitlines()
  bytes_active=0
  bytes_total=0
  for doc in documents:
   n=len(doc.encode())
   bytes_total+=n
   stats=Counter(rows=1,bytes=n)
   if n>=4096 and not doc.isascii():
    first=next((i for i,c in enumerate(doc) if c.encode()[0] in leads),None)
    cut=next((i for i,c in enumerate(doc) if c in norm and (ord(c)>=65536 or not letters.isdisjoint(norm[c]))),None)
    stats.update(active=1,active_bytes=n,cuts=int(cut is not None),changed=int(doc.translate(fold)!=doc),start_miss=int(first is None),lead_skip=len(doc[:first].encode()))
    bytes_active+=n
   for cohort in ('all',lang):
    coverage[cohort,band]+=stats
  if bytes_active:
   affected[name]=bytes_active/bytes_total
for k,v in sorted(coverage.items()):print(*k,dict(v))
print('Affected natural dictionaries',len(affected))
history={}
for subdir,panels in [('probe','natural-other natural-cjk novel-s novel-hold-s language-s rules-eval'),('exposure','confirm-eval hold-eval fresh-eval')]:
 for panel in panels.split():
  units=defaultdict(list)
  path=Path('../../eleventh',subdir,'runs',panel+'-views11.tsv')
  for row in csv.DictReader(path.open(),delimiter='\t'):
   if row['side']!='1': continue
   kind,name,api=row['cell'].split('/')
   if api not in ('find_all_into','match_ids_into'):continue
   units[name,api].append(int(row['cpu_ns'])/(int(row['passes'])*int(row['units_per_pass'])))
  for (name,api),samples in units.items():
   history[(panel,name,api)]=median(samples)
for title,pred in [
 ('all',lambda p,n,a:True),
 ('all long', lambda p,n,a:'-long-' in n),
 ('natural',lambda p,n,a:p.startswith('natural')),
 ('natural long',lambda p,n,a:p.startswith('natural') and '-long-' in n),
 ('natural other long',lambda p,n,a:p=='natural-other' and '-long-' in n),
 ('natural other long IDs',lambda p,n,a:p=='natural-other' and '-long-' in n and a=='match_ids_into'),
 ('natural other long positions',lambda p,n,a:p=='natural-other' and '-long-' in n and a=='find_all_into'),
 ]:
 cells={k:u for k,u in history.items() if pred(*k)}
 active={k:u for k,u in cells.items() if k[0].startswith('natural') and k[1] in affected}
 print(title,len(active),'of',len(cells),'unit share %.2f%%'%(100*sum(active.values())/sum(cells.values())), 'byte weighted %.2f%%'%(100*sum(u*affected[k[1]] for k,u in active.items())/sum(cells.values())))

