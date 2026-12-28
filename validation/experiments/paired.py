from pathlib import Path
from statistics import median
import csv,io,resource,subprocess,sys
n=7
a,b=sys.argv[1:3]
cases=('both hotel is_match','both hotel find','both paragraph is_match','route-t15 hotel is_match','alarm hotel find_all_into')
def cpu():
 r=resource.getrusage(resource.RUSAGE_CHILDREN)
 return r.ru_utime+r.ru_stime
def run(bin,case):
 g,s,q=case.split()
 t0=cpu()
 data=subprocess.check_output(['../panel-'+bin,'--group',g,'--source',s,'--api',q,'--rounds','8','--repeat','96' if s!='paragraph' else '40'],text=True)
 t=cpu()-t0
 rows=list(csv.DictReader(io.StringIO(data),delimiter='\t'))
 r=rows[0]; assert len(rows)==8
 d=int(r['repeat'])*int(r['docs'])
 return [r['signature'],t*1e9/(d*len(rows)),median(float(x['ns'])/d for x in rows)]
for case in cases:
 values=[]
 for i in range(n):
  u={a:[],b:[]}
  for v in ([a,b,b,a] if i%2==0 else [b,a,a,b]):
   rec=run(v,case)
   if len(u[a])+len(u[b])==0: signature=rec[0]
   assert rec[0]==signature
   u[v].append(rec[1:])
  old,alt=([sum(col)/2 for col in zip(*u[v])] for v in [a,b])
  print('block',case,i,*[round(x,2) for x in (old[0],alt[0],old[1],alt[1])],flush=True)
  values.append((alt[0]/old[0],alt[1]/old[1]))
 print('summary',case,'cpu/wall mean medians',*[round((median(c)-1)*100,2) for c in zip(*values)],'CPU losses',sum(int(row[0]>1) for row in values),flush=True)
