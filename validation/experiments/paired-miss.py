from statistics import median
import resource,subprocess
def cpu():
 r=resource.getrusage(resource.RUSAGE_CHILDREN)
 return (r.ru_utime+r.ru_stime)*1000
def run(bin):
 t0=cpu()
 result=subprocess.check_output(['./miss-'+bin,'1600000'],text=True)
 cpu_ms=cpu()-t0
 rows=[list(map(int,x.split())) for x in result.splitlines()]
 assert [r[0] for r in rows]==[48,64,128,256,383,512]
 return {n:t/c for n,c,t in rows}|{"CPU_ms":cpu_ms}
deltas={}
for i in range(7):
 u={'trial':[],'serial':[]}
 for b in (['trial','serial','serial','trial'] if i%2==0 else ['serial','trial','trial','serial']):u[b].append(run(b))
 for c in u['trial'][0]:
  a,b=[sum(rec[c] for rec in u[name])/2 for name in ['trial','serial']]
  deltas.setdefault(c,[]).append((a,b,b/a-1))
  print('block',i,c,round(a,2),round(b,2),round(100*(b/a-1),1),flush=True)
for c,vals in deltas.items():
 a,b,p=map(median,zip(*vals))
 print('summary',c,round(a,2),round(b,2),round(p*100,2),sum(delta>0 for _,_,delta in vals))
