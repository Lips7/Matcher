"""Compare the CPU build premium, full-scan savings and requested heap bytes under the third plan."""
from analysis import n, median, mean, expm1, D, defaultdict, csv
import math
def mem(v):
 src=D/'results'/f'memory-{v}.txt'
 if not src.exists():return {}
 data={}
 for line in src.read_text().splitlines():
  panel,case,op,calls,peak,held=line.split('\t')
  assert op=='build'
  _,name=case.split('/')
  data[name.replace('-short-', '-')]=(int(calls),int(peak),int(held))
 return data
a,b=mem('lean'),mem('third')
def timed(group):
 name=D/f'runs/{group}-third.tsv'
 plan={}
 n.read(D/f'runs/{group}-lean-aa.tsv',plan=plan)
 values=n.read(name,plan=plan)
 costs=defaultdict(list)
 for row in csv.DictReader(name.open(),delimiter='\t'):
  if row['side']=='0':
   costs[row['cell']].append(int(row['cpu_ns'])/int(row['passes'])/int(row['units_per_pass']))
 records=defaultdict(dict)
 for k,pairs in values.items():
  _,case,op=k.split('/')
  language,length,dictionary=case.split('-')
  base=median(costs[k])
  records[language+'-'+dictionary][length,op]=base*expm1(median(c for c,w in pairs))
 return records
def line(name,builders,queries,keys):
 mib=[]
 build=mean(builders[k]['short','build'] for k in keys)
 delta=lambda call:mean(d for k in keys for (length,op),d in queries[k].items() if call(length,op))
 save=lambda tag:-delta(lambda t,o:t==tag or tag=='all' or (tag=='full' and o!='is_match') or (tag=='bool' and o=='is_match'))
 cost=lambda saving: str(math.ceil(max(0,build)/saving)) if saving>0 else '-'
 savings=[save(t) for t in ['short','medium','long','all','full','bool']]
 print(f'{name:24} {len(keys):2} {build/1000:9.1f}',*(f'{x:8.1f}' for x in savings),*(f'{cost(v):>6}' for v in savings[:4]),end='')
 if all(k in a and k in b for k in keys):
  for i in [1,2]:
   old=sum(a[k][i] for k in keys)
   new=sum(b[k][i] for k in keys)
   print(f' {old/1024/len(keys):9.1f} {new/1024/len(keys):9.1f} {new/old-1:+8.2%}',end='')
 print()
print('CPU build extra (microseconds), CPU/query saved (ns), estimated break-even queries, peak and retained requested heap KiB in dev builds')
print('set                      n  build_us    short    medium     long      all    full     bool  short medium long    all   peak A    peak B     ratio   held A    held B      ratio')
for family in ['natural','natural-ko','novel','language','novel-hold']:
 if not (D/f'runs/{family}-build-third.tsv').exists():continue
 builds=timed(family+'-build')
 queries=timed(family+'-s')
 assert builds.keys()==queries.keys()
 for k in sorted(builds):line(k,builds,queries,[k])
 line(family,builds,queries,builds.keys())
