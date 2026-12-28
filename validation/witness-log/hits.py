from pathlib import Path
import os
root=Path(os.environ['MATCHER_BENCH_DATA'])
for n in (128,1024,4096,16384,32768):
 w=(root/f'en-{n}.txt').read_bytes().splitlines()
 m=max(map(len,w))
 for s in ('dev','holdout'):
  t=(root/s/'en-long.txt').read_bytes().splitlines()
  print(s,n,m)
  for i,b in enumerate(t):
   f=sorted((p+len(q),p) for q in w if (p:=b.find(q))!=-1)
   lens=[]
   for k in (2,3,4,6,8):
    stride=(len(b)-m+1)//k
    lens.append((min(e-min(k-1,p//stride)*stride for e,p in f)*k))
   print(i,len(b),len(f),f[0][0],lens, [p for e,p in f[:8]])
