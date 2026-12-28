from pathlib import Path
import os
L=Path(os.environ["L"])
exec((L/"work.py").read_text().replace('''   width=(len(t[i])-start)//k
   o=start-m+1
   return min((e-(o+max(0,min(k-1,(p-o)//width))*width))*k for e,p in hits[i] if e>start)''','''   if k==6: k=10**5
   x=0
   while True:
    n=min(k,len(t[i])-start)
    width=n//6
    o=start-m+1
    ends=[e-(o+max(0,min(5,(p-o)//width))*width) for e,p in hits[i] if start<e<=start+n]
    if ends: return x+min(ends)*6
    x+=n+6*(m-1)
    start+=n''').replace('range(2,9)','(384,768,1024,1536,2048,3072,4096)').replace('sim(9999,1)','sim(9999,6)'))
