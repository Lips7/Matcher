from impact import *
def nibbles(alph):
 keys=sorted(c.encode()[:3] for c,v in N.items() if not alph.isdisjoint(v))
 assert all(len(k)==3 for k in keys)
 leads=sorted({k[0] for k in keys})
 n=len(leads)
 assert n<=8
 T=[[[0]*16 for _ in range(2)] for i in range(3)]
 P=Counter(k[:2] for k in keys)
 for k in keys:
  if P[k[:2]]==1 and n<8:
   bit=1<<n;n+=1
  else:bit=1<<leads.index(k[0])
  for i,x in enumerate(k):
   T[i][0][x&15]|=bit
   T[i][1][x>>4]|=bit
 rows=[[lo[b&15]&hi[b>>4] for b in range(256)] for lo,hi in T]
 a,b,c=rows
 assert all(a[x]&b[y]&c[z] for x,y,z in keys)
 assert not any(a[:224])
 return rows
if __name__=='__main__':
 count=Counter()
 for nm,r in A.items():
  if not r['index'].startswith('prefix'):continue
  lines=(D/(nm+'.rules')).read_text().splitlines()
  alph=set(''.join(w for w,_,_ in terms(lines,True)))
  a,b,c=nibbles(alph)
  stats=Counter()
  for width in ['short','medium','long']:
   docs=(D/(nm.replace('medium',width)+'.docs')).read_text().splitlines()
   for doc in docs:
    data=doc.encode()
    shots=sum(1 for i in range(len(data)-2) if a[data[i]]&b[data[i+1]]&c[data[i+2]])
    stats['rows']+=1
    if len(data)>=128:
     stats.update(scanned=1,bytes=len(data),possible=shots,positive=int(shots!=0))
    else:stats['short_positive']+=int(shots!=0)
  print(nm,dict(stats))
  count.update(stats)
 print('total',dict(count))
