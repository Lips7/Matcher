from pathlib import Path
from collections import defaultdict,Counter
import re
tr=dict(l.split('\t',1) for l in Path('/workspace/Matcher/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
def fold(s):return ''.join(tr.get(c,c) for c in s)
def toks(s):return [t.removeprefix(r'\b').removesuffix(r'\b') for t in re.sub(r'\{[^}]*\}', '',s).replace('~','&').replace('|','&').split('&')]
def word(ch):return ch=='_' or ch.isalnum()
def guards(x,b,e):return (not b or not word(x[b-1])) and (e==len(x) or not word(x[e]))
res=defaultdict(Counter)
base=Path('/workspace/scratch/continuum/unstable/novel/external')
for line in (base/'index.tsv').read_text().splitlines():
 case,scope,nd,nw=line.split('\t')
 lg,size,band=case.split('-')
 rules=(base/(case+'.rules')).read_text().splitlines()
 words=defaultdict(list)
 for i,r in enumerate(rules):
  for t in toks(r):
   words[t if i%2==0 else fold(t)].append((i%2==0,r.startswith(r'\b'),2 if '{' in r else 1))
 for doc in (base/(case+'.docs')).read_text().splitlines():
  if any(c in tr and not c.isascii() for c in doc):continue
  text=fold(doc)
  assert len(doc)==len(text)
  out=Counter(rows=1,bytes=len(doc.encode()))
  for spelling,sinks in words.items():
   key=fold(spelling)
   i=text.find(key)
   if i<0:continue
   out['distinct']+=1
   old=cross=ready=False
   have=[0]*len(sinks)
   counted=any(n>1 for _,_,n in sinks)
   while i>=0:
    j=i+len(key);out['hits']+=1;out['targets']+=len(sinks)
    out['old']+=old;out['cross']+=cross;out['ready']+=ready;out['counted']+=counted
    if not ready:
     ok=sat=now=True
     for k,(raw,g,n) in enumerate(sinks):
      if (raw and doc[i:j]!=spelling) or (g and not guards(text,i,j)):ok=sat=now=False;continue
      have[k]+=1
      sat &= have[k]>=n;now &= n==1 or have[k]==n
     old|=ok and not counted;cross|=now;ready|=sat
    i=text.find(key,i+1)
  for h in [band,'all']:res[(size,'long' if out['bytes']>=4096 else ('medium' if out['bytes']>=384 else 'short'),h)]+=out
fields='rows bytes hits distinct targets counted old cross ready'
print('panel actual band',fields)
for (s,k,g),v in sorted(res.items()):
 print(s,k,g,*(v[x] for x in fields.split()))

