"""Upper bounds before scanner dispatch. See retire-review.md for assumptions."""
import os
from pathlib import Path
os.chdir(Path(__file__).resolve().parents[1])
from pathlib import Path
from collections import defaultdict,Counter
import re
tr=dict(l.split('\t',1) for l in Path('/workspace/Matcher/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
def fold(s):return ''.join(tr.get(c,c) for c in s)
def toks(s):return [t.removeprefix(r'\b').removesuffix(r'\b') for t in re.sub(r'\{[^}]*\}', '',s).replace('~','&').replace('|','&').split('&')]
def word(ch):return ch=='_' or ch.isalnum()
def guards(x,b,e):return (not b or not word(x[b-1])) and (e==len(x) or not word(x[e]))
res=defaultdict(Counter)
for sub in ('novel','language'):
 base=Path('../continuum/unstable')/sub/'external'
 for line in (base/'index.tsv').read_text().splitlines():
  case,scope,nd,nw=line.split('\t')
  lg,size,band=case.split('-')
  rules=(base/(case+'.rules')).read_text().splitlines()
  words={}
  unnormalized=False
  for i,r in enumerate(rules):
   guard=r.startswith(r'\b')
   for t in toks(r):
    if i%2==0 and fold(t)!=t:unnormalized=True
    wordkey=fold(t)
    words.setdefault(wordkey,set()).add((t if i%2==0 else None,guard,'{' in r))
  keys=list(words)
  ascii_ok=all(re.search('[a-z]',w) for w in keys) and len({w[0] for w in keys if w[0].isascii()})>=4 and (len(keys)>64 or sum(len(w.encode()) for w in keys)<=512)
  dense_nonascii=not min(keys)[0].isascii()
  klass=('mixed' if unnormalized else 'stable')+('-ascii' if ascii_ok else '-wide' if dense_nonascii else '-partial')
  out=Counter(sets=1,docs=int(nd))
  lens={len(k) for k in keys}
  for doc in (base/(case+'.docs')).read_text().splitlines():
   text=fold(doc)
   out['bytes']+=len(doc.encode())
   if text!=doc:out['diff']+=1
   special=any(c in tr and not c.isascii() for c in doc)
   out['nonascii']+=special
   counts=Counter()
   for i in range(len(text)):
    for n in lens:
     j=i+n
     if j>len(text):continue
     key=text[i:j]
     if key not in words:continue
     out['hits']+=1
     if n<=3:out['tiny']+=1
     for raw,g,count in words[key]:
      out['targets']+=1
      if g:out['guardw']+=1
      # Direct coordinates only if each scalar preserves its width
      if special: continue
      if raw is not None and raw!=doc[i:j]:
       out['rawreject']+=1;continue
      if g and not guards(text,i,j):
       out['greject']+=1;continue
      counts[key,raw,g,count]+=1
   out['usable']+=sum(counts.values())
   out['spent']+=sum(max(0,v-(2 if key[3] else 1)) for key,v in counts.items())
  for g in ('*',klass,band,sub):res[(size,g)]+=out
print('width cls sets docs bytes diff nonascii hits tiny targets guardw rawreject greject usable spent')
for (s,g),v in sorted(res.items()):
 print(s,g,*(v[x] for x in 'sets docs bytes diff nonascii hits tiny targets guardw rawreject greject usable spent'.split()))

