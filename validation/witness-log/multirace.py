from pathlib import Path
import os
L=Path(os.environ["L"])
exec((L/"work.py").read_text().replace('''   width=(len(t[i])-start)//k
   o=start-m+1
   return min((e-(o+max(0,min(k-1,(p-o)//width))*width))*k for e,p in hits[i] if e>start)''','''   width=min(k,(len(t[i])-start)//6)
   o=start-m+1
   starts=[o, o+width, o+2*width, len(t[i])-3*width-m+1, len(t[i])-2*width-m+1, len(t[i])-width-m+1]
   if k==6: return min((e-(o+max(0,min(5,(p-o)//((len(t[i])-start)//6)))*((len(t[i])-start)//6)))*6 for e,p in hits[i] if e>start)
   ends=[e-x for x in starts for e,p in hits[i] if p>=x and e-x<=width+m-1]
   if ends: return min(ends)*6
   start+=3*width
   width2=(len(t[i])-3*width-start)//6
   o=start-m+1
   return (width+m-1+min(e-(o+max(0,min(5,(p-o)//width2))*width2) for e,p in hits[i] if e>start))*6''').replace('range(2,9)','(32,64,128,256,512,1024)').replace('sim(9999,1)','sim(9999,6)').replace('work(i,m-1,6)','work(i,m-1,6)'))
