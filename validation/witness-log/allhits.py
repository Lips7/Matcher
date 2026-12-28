from pathlib import Path
import os
root=Path(os.environ['MATCHER_BENCH_DATA'])
for n in (128,1024,4096):
 w=(root/f'en-{n}.txt').read_bytes().splitlines()
 m=max(map(len,w))
 for s in ('dev','holdout'):
  t=(root/s/'en-long.txt').read_bytes().splitlines()
  print(s,n,m)
  for i,b in enumerate(t):
   f=[]
   for q in w:
    p=-1
    while (p:=b.find(q,p+1))!=-1: f.append((p+len(q),p,q.decode()))
   f.sort()
   lens=[]
   for k in (2,3,4,6,8):
    stride=(len(b)-m+1)//k
    lens.append((min(e-min(k-1,p//stride)*stride for e,p,_ in f)*k))
   print(i,len(b),len(f),f[0][0],lens, [(p,q) for e,p,q in f[:12]])
