"""Build normalization queries on documented training vocabulary and test text."""
from pathlib import Path
import hashlib, random
root=Path(__file__).resolve().parent
flow=root.parents[1]/'flow'
mapping=root.parents[2]/"Matcher/matcher_rs/process_map/NORMALIZE.txt"
m = dict(line.rstrip("\r\n").split("\t",1) for line in mapping.open() if line.strip("\r\n"))
def norm(s): return ''.join(m.get(ch,ch) for ch in s).encode()
d=root/'data/external'
d.mkdir(exist_ok=True,parents=True)
plans={'first': [],'batch': [], 'core': []}
for panel in ['singles','matrix-direct','batch']:
 for line in (root.parent/'plans'/f'{panel}.txt').read_text().splitlines():
  if ('norm' in line or 'fold' in line) and line.rsplit('/',1)[-1] in ('find','batch_find'):
   plans['core'].append(line)
index=[]
pinned=[]
census=['case\tdocs\tterms\tnonASCII\tfirst64\tlate\tmiss\tascii']
def write_file(name,data):
 (d/name).write_bytes(data)
 pinned.append(hashlib.sha256(data).hexdigest()+'  '+name)
for lang in ('de','es','en','fr','it','nl'):
 data=(flow/('data' if lang in ('de','es','en') else 'confirm-log/work/data'))/'external'
 for length in ['short','medium','long']:
  for band in ['norm','midrank','infrequent']:
   name=f'{lang}-{length}-{band}'
   docs=(data/(name+'.docs')).read_bytes()
   rules=(data/(name+'.rules')).read_bytes()
   write_file(name+'.docs',docs)
   write_file(name+'.rules',rules)
   rows=docs.decode().splitlines()
   nwords=len(rules.decode().splitlines())
   words={norm(w) for w in rules.decode().splitlines()}
   w=max(map(len,words))
   early=late=miss=0
   for doc in rows:
    prefix=norm(doc.encode()[:64].decode('utf8','ignore'))
    first=min((prefix.index(term) for term in words if term in prefix),default=None)
    if first is not None and (first==0 or first + w <= len(prefix)): early+=1
    else:
     view=norm(doc)
     if any(term in view for term in words): late+=1
     else: miss+=1
   census.append(f'{name}\t{len(rows)}\t{len(words)}\t{sum(not t.isascii() for t in words)}\t{early}\t{late}\t{miss}\t{sum(doc.isascii() for doc in rows)}')
   index.append(f'{name}\tnormalize\t{len(rows)}\t{nwords}')
   plans['first'].append(f'external/{name}/find')
   if length!='short': plans['batch'].append(f'external/{name}/batch_find')
write_file('index.tsv', ('\n'.join(index)+'\n').encode())
for name,plan in plans.items():
 random.Random(245).shuffle(plan)
 (root/(name+'.txt')).write_text('\n'.join(plan)+'\n')
(root/'census.tsv').write_text('\n'.join(census)+'\n')
(root/'inputs.sha256').write_text('\n'.join(pinned)+'\n')
