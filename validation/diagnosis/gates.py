from probe import *
from short_terms import plan

def gate(keys):
  words=[s.encode() for s in keys]
  p=[(0,1,2,3)]
  if not (16<=len(words)<=512 and min(map(len,words))>=4 and max(map(len,words))<=64 and any(w[0]<128 for w in words)):return
  tables=[[0]*64 for _ in pairs];loads=[0]*8
  def key(x):
    a,b,c,d=[z&223 for z in x[:4]]
    return ((a-2*b)&63,(b-2*c)&63,(c-2*a)&63,(c-2*d)&63,(d-2*b)&63,(d-2*a)&63,(b-2*a)&63,(c-2*b)&63,(a-2*c)&63,(d-2*c)&63,(b-2*d)&63,(a-2*d)&63)
  for w in words:
    ids=key(w)
    k=max(range(8),key=lambda bit:(6*sum(bool(x[i]&(1<<bit)) for i,x in zip(ids,tables))-loads[bit],bit))
    loads[k]+=1
    for i,x in zip(ids,tables):x[i]|=1<<k
  def survives(x):
    m=255
    for i,row in zip(key(x),tables):
      m&=row[i]
      if not m: return False
    return True
  hits=total=wrapped=wtotal=0
  for i,w in enumerate(words):
    tail=w+words[(37*i+1)%len(words)][:3]
    for j in range(1,len(w)):
       h=survives(tail[j:])
       if j<=len(w)-4:hits+=h;total+=1
       wrapped+=h;wtotal+=1
  distinct=[len(set(w[j]&31 for w in words)) for j in range(4)]
  return len(words),sum(w[0]<128 for w in words),*distinct,hits,total,wrapped,wtotal,round(100*hits/max(total,1),2),round(100*wrapped/wtotal,2),int(hits>6+total//12),int(wrapped>6+wtotal//12)

print('family lang tag group n ascii x0 x1 x2 x3 interior ninterior wrapped nwrapped pct wpct gate_all gate_wrap')
def row(*a):
  b=gate(a[-1])
  if b:print(*a[:-1],*b)
for family,lang,band,tag,rules,keys,source,unstable,docs in plan():
 if band!='medium':continue
 if not unstable:row(family,lang,tag,'stable',keys)
 elif family in ['natural','language','novel']:
  row(family,lang,tag,'raw',sorted(set(w for r in rules[::2]for w in terms(r))))
  row(family,lang,tag,'folded',sorted(set(normal(w)for r in rules[1::2]for w in terms(r))))
 else:row(family,lang,tag,'other',source)
