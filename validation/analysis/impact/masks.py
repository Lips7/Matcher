from impact import *
from statistics import median
def trigrams(keys):
 assert all(len(c.encode())>=3 for c in keys)
 pairs=defaultdict(set)
 for c in keys:
  h=c.encode()
  pairs[h[:2]].add(h[2])
 leads={p[0] for p in pairs}
 assert len(leads)<=8
 separate=set(sorted(p for p,v in pairs.items() if len(v)==1)[:8-len(leads)])
 merged=defaultdict(set)
 for p,v in pairs.items():
  if p not in separate:merged[p[0]].update(v)
 return {p: v if p in separate else merged[p[0]] for p,v in pairs.items()}
def eligible(c,label,K,P,T):
 b=c.encode()
 if len(b)<2:return False
 if label=='current' or label=='coarse':return (b[0],b[1]>>3) in P
 if label=='leads':return b[0] in P
 if label.startswith('pair'):return b[:2] in P
 if label.startswith('tri'):return len(b)>2 and b[2] in T.get(b[:2],())
 raise ValueError(label)
def evaluate(sig,doc,L):
 vec=len(doc.encode())>=128
 C=Counter(rows=1,bytes=len(doc.encode()),chars=len(doc))
 for label,(K,P,T) in sig.items():
  assert K.isdisjoint(doc)
  offsets=[]
  n=0
  candidates=[]
  for c in doc:
   offsets.append(n)
   if eligible(c,label,K,P,T):candidates.append(n)
   n+=len(c.encode())
  for step in (16,32,64):
   last=0
   ext=2 if label.startswith('tri') else 1
   blocks=(n-ext)//step if vec else 0
   blocks=max(0,blocks)
   cap=step//8
   from collections import Counter as counter
   per=counter(j//step for j in candidates)
   dense=next((a for a in sorted(per) if a<blocks and per[a]>cap),None)
   upto=(blocks if dense is None else dense)*step
   import bisect
   tail=len(doc)-bisect.bisect_left(offsets,upto)
   stats=Counter(C)
   stats.update(vec=int(vec),blocks=blocks if dense is None else dense+1,dense=int(dense is not None),tail=tail,validated=bisect.bisect_left(candidates,upto),possible=len(candidates),possible_docs=int(bool(candidates)))
   yield label,step,stats
def tables(label,K):
 if label.startswith('tri'):
  T=trigrams(K)
  A=K,None,T
 elif label=='coarse' or label=='current':
  A=K,{(h[0],h[1]>>3) for c in K for h in [c.encode()]},None
 elif label=='leads':
  A=K,{c.encode()[0] for c in K},None
 elif label.startswith('pair'):
  A=K,{c.encode()[:2] for c in K},None
 assert all(eligible(c,label,*A) for c in K)
 return A
def run():
 accum=defaultdict(Counter)
 dicts=[]
 for nm,r in A.items():
  if not r['index'].startswith('prefix'):continue
  lang=nm[:2]
  lines=(D/(nm+'.rules')).read_text().splitlines()
  d=classify(lines)
  assert not (d['raw_unstable'] or d['guards'] or d['destroys'])
  I=d['impact']
  alpha=set(''.join(w for w,_,_ in terms(lines[1::2],True)))
  U={c for c,v in N.items() if not alpha.isdisjoint(v)}
  assert I<=U<=B
  all_alpha=set(''.join(w for w,_,_ in terms(lines,True)))
  V={c for c,v in N.items() if not all_alpha.isdisjoint(v)}
  assert U<=V<=B
  sig={l:tables(l,k) for l,k in [('current',B),('leads',I),('coarse',I),('pair',I),('pair.loose',U),('tri',I),('tri.loose',U),('tri.all',V)]}
  dicts.append((nm,len(I),len(U),len(V),len({c.encode()[0] for c in U})))
  for width in ['short','medium','long']:
   case=nm.replace('-medium-','-'+width+'-')
   assert (D/(case+'.rules')).read_text().splitlines()==lines
   docs=(D/(case+'.docs')).read_text().splitlines()
   for doc in docs:
    for label,step,stats in evaluate(sig,doc,lang):
     for sub in [('all',width),(lang,width),(lang,'all'),('all','all')]:
      accum[sub+(step,label)].update(stats)
 cols=['rows','bytes','chars','vec','blocks','dense','tail','validated','possible','possible_docs']
 with open('masks.tsv','w') as f:
  print('language','width','step','mask',*cols,sep='\t',file=f)
  for k,v in sorted(accum.items()):print(*k,*(v[c] for c in cols),sep='\t',file=f)
 with open('dicts.tsv','w') as f:
  print('dictionary','impact','loose','all','leads',sep='\t',file=f)
  for x in dicts:print(*x,sep='\t',file=f)
if __name__=='__main__':run()

