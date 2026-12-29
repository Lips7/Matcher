"""Static verification of impact13's actual table build and overlap-tail procedure."""
from impact import *
from statistics import median

def exact_tables(alph):
 keys=sorted(c.encode()[:3] for c,v in N.items() if not alph.isdisjoint(v))
 assert all(len(k)==3 for k in keys)
 leads=sorted({k[0] for k in keys})
 n=len(leads)
 assert n<=8
 first=[0]*64
 second=[0]*64
 third=[0]*64
 pair=Counter(k[:2] for k in keys)
 for a,b,c in keys:
  if pair[bytes([a,b])]==1 and n<8:
   bit=1<<n; n+=1
  else:bit=1<<leads.index(a)
  first[a&63]|=bit
  second[b&63]|=bit
  third[c&63]|=bit
 for a,b,c in keys:
  assert first[a&63]&second[b&63]&third[c&63]
 return first,second,third

def fold(row):
 return [a|b|c|d for a,b,c,d in zip(row,row[16:],row[32:],row[48:])]

def scan(rows,doc,step,coarse):
 a,b,c=rows
 data=doc.encode()
 if coarse:
  a,b,c=map(fold,rows);mask=15
 else:mask=63
 at=0; last=len(data)-step-2; blocks=0; candidates=0; laden=0
 assert len(data)>=128
 while True:
  blocks+=1
  hits=0
  for i in range(at,at+step):
   if data[i]>=224 and (a[data[i]&mask]&b[data[i+1]&mask]&c[data[i+2]&mask]):
    hits+=1
  candidates+=hits;laden+=int(hits>0)
  if at==last:return blocks,candidates,laden
  at=min(last,at+step)

seen=defaultdict(Counter)
active={}
for nm,r in A.items():
 if not r['index'].startswith('prefix'):continue
 lang=nm[:2]
 lines=(D/(nm+'.rules')).read_text().splitlines()
 alph=set(''.join(w for w,_,_ in terms(lines,True)))
 rows=exact_tables(alph)
 for width in ['short','medium','long']:
  case=nm.replace('-medium-','-'+width+'-')
  docs=(D/(case+'.docs')).read_text().splitlines()
  for doc in docs:
   if len(doc.encode())<128:continue
   active[case]=True
   stats=Counter(rows=1,bytes=len(doc.encode()),chars=len(doc))
   for step in (16,32,64):
    blocks,cand,laden=scan(rows,doc,step,step==32)
    if step !=32: assert cand==0
    stats.update({'blocks'+str(step):blocks,'possible'+str(step):cand,'laden'+str(step):laden})
   for k in [(lang,width),(lang,'total'),('total',width),('total','total')]:
    seen[k].update(stats)
print('normalized source pages',len({ord(c)>>8 for c in N}),'active page slots',len({ord(c)>>8 for c in N})*256)
for k,v in sorted(seen.items()):print(*k,dict(v))
for panel in ('natural-cjk','natural-cjk-batch'):
 costs=defaultdict(list)
 path=Path('../../eleventh/probe/runs/'+panel+'-views11.tsv')
 for row in csv.DictReader(path.open(),delimiter='\t'):
  if row['side']!='1':continue
  _,nm,api=row['cell'].split('/')
  costs[nm,api].append(int(row['cpu_ns'])/(int(row['passes'])*int(row['units_per_pass'])))
 for name,keys in [('full',('find_all_into','match_ids_into','batch_find_all','batch_match_ids')),('all',tuple({k[1] for k in costs}))]:
  selected={k:median(v) for k,v in costs.items() if k[1] in keys}
  covered={k:v for k,v in selected.items() if k[0] in active}
  print(panel,name,len(covered),'of',len(selected),'cost %',round(100*sum(covered.values())/sum(selected.values()),2))
