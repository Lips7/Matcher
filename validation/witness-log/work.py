from pathlib import Path
import os, statistics
root=Path(os.environ['MATCHER_BENCH_DATA'])
for n in (128,1024,4096):
 w=(root/f'en-{n}.txt').read_bytes().splitlines()
 m=max(map(len,w))
 for s in ('dev','holdout'):
  t=(root/s/'en-long.txt').read_bytes().splitlines()
  print(s,n,m)
  hits=[]
  for i,b in enumerate(t):
   f=[]
   for q in w:
    p=-1
    while (p:=b.find(q,p+1))!=-1: f.append((p+len(q),p))
   hits.append(sorted(f))
  def work(i,start,k=1):
   width=(len(t[i])-start)//k
   o=start-m+1
   return min((e-(o+max(0,min(k-1,(p-o)//width))*width))*k for e,p in hits[i] if e>start)
  def sim(probe,k):
   a={i:0 for i in range(4)}
   i=4
   cost=0
   while True:
    at=min(hits[j][0][0]-start for j,start in a.items())
    if at>probe:
      cost+=4*probe
      cost+=sum(work(j,start+probe,k) for j,start in a.items())
      a.clear()
    else:
      cost+=4*at
      a={j:start+at for j,start in a.items() if start+at<hits[j][0][0]}
    while len(a)<4 and i<len(t):
     a[i]=0
     i+=1
    if len(a)<4: break
   for j,start in a.items():
    x=min(hits[j][0][0]-start,64)
    cost+=x*2.6
    if x==64 and hits[j][0][0]>start+64: cost+=work(j,start+64,6)
   return cost
  print('base', sim(9999,1),'single',sum(work(i,m-1,6) for i in range(8)))
  for k in range(2,9):
   print(k,[round(sim(p,k)/sim(9999,1),2) for p in (32,64,128,256,512,1024)])
