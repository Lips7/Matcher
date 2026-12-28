"""Read scheduled controls using the native worker's paired drift rules."""
from pathlib import Path
import math,sys,statistics as s,collections as c
A=Path(__file__).resolve().parent
sys.path.insert(0,str(A.parents[2]/'Matcher/scripts/perf'))
sys.path.insert(0,str(A.parents[1]/'scripts/perf'))
import native_report as n
name=sys.argv[1] if len(sys.argv)>1 else 'key-ids'
def summarize(rows):
 cpu,wall=[math.expm1(s.mean(t))*100 for t in list(zip(*rows))[1:3]]
 return f'{len(rows):3} {cpu:+7.2f} {wall:+7.2f} {sum(t[3]<0 for t in rows):3} {sum(t[3]>0 for t in rows):3}'
groups=c.defaultdict(list)
print('panel/shape                                 n CPU%  wall%  lower higher')
for p in sys.argv[2:] or ('key-extra','key-late','key-regular','key-builtin','keybatch-extra','keybatch-late','keybatch-regular'):
 layout={}
 control,sample=(A/f'{p}-{name}-{mode}.tsv' for mode in ('aa','trial'))
 plan=(A/f'{p}.txt').read_text().splitlines()
 if not sample.is_file() or sample.read_text().count('\n')!=len(plan)*(72 if p.startswith('spot-') else 32)+1:
  print('pending',p)
  continue
 a=n.read(control,plan=layout)
 b=n.read(sample,plan=layout)
 assert list(a)==plan and list(b)==plan
 noise=n.drift(a)
 print(p,'CPU, wall drift',*(round(100*math.expm1(t),2) for t in noise))
 for cell,pairs in b.items():
  cpu,wall=map(s.median,zip(*pairs))
  suite,case,api=cell.split('/')
  d=n.direction(pairs,noise)
  row=(cell,cpu,wall,d)
  groups[p].append(row)
  groups[p+' '+api].append(row)
  if suite=='external':
   lang,size,band=case.split('-',2)
   # All normalized words in English and Indonesian are ASCII. The
   # Dutch infrequent list contains two words with non-ASCII bytes.
   stream=(lang in ('en','id') or (lang=='nl' and band!='infrequent'))
   kind='ASCII dictionary' if stream else 'mixed dictionary'
   groups[kind+' '+api].append(row)
   groups[kind+' '+api+' '+size].append(row)
   for k in (api,api+' '+size,api+' '+size+' '+band,api+' '+band):
    groups['native '+k].append(row)
  if d>0 or (abs(cpu)>math.log(1.22) and cpu>0):
   print('cost',cell,f'{math.expm1(cpu):+.2%}',f'{math.expm1(wall):+.2%}',d)
for k in sorted(groups):print(f'{k:40}',summarize(groups[k]))
