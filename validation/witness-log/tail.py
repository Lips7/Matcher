from pathlib import Path
import os
L=Path(os.environ["L"])
exec((L/"work.py").read_text().replace('''   width=(len(t[i])-start)//k
   o=start-m+1
   return min((e-(o+max(0,min(k-1,(p-o)//width))*width))*k for e,p in hits[i] if e>start)''','''   if k==6:
    width=(len(t[i])-start)//k
    o=start-m+1
    return min((e-(o+max(0,min(k-1,(p-o)//width))*width))*k for e,p in hits[i] if e>start)
   N=4
   o=start-m+1
   tail=len(t[i])-k
   if any(p>=tail for e,p in hits[i]): return k
   width=(tail+m-1-start)//N
   return k+min((e-(o+max(0,min(N-1,(p-o)//width))*width))*N for e,p in hits[i] if e>start)''').replace('range(2,9)','(32,64,128,256,512,1024)').replace('sim(9999,1)','sim(9999,6)'))
