import sys,math
from pathlib import Path
from collections import defaultdict
from statistics import median
sys.path.insert(0,"scripts/perf")
import native_report as n
root=Path(__file__).resolve().parent
for suffix in sys.argv[1:]:
 print(suffix)
 probe='-ext' not in suffix
 plan={}
 sample=n.read(root/(suffix+'.tsv'),plan=plan)
 aa=root/(suffix.replace('7ax-','7x-')+'.tsv')
 if aa.exists() and aa!=root/(suffix+'.tsv'):
  noise=n.drift(n.read(aa,plan=plan))
  print("AA",*[f'{math.expm1(x):.2%}'for x in noise])
 else: noise=(math.log(1.05),)*2;print("exploratory 5% cell threshold")
 result=defaultdict(dict)
 for key,rows in sample.items():
  suite,case,api=key.split('/')
  lang=case.split('-')[0]
  result['all'][key]=rows
  result[lang][key]=rows
  result[api][key]=rows
  if probe:
   length,shape=case.split('-probe-')[1].split('-')
   for cls in [length,shape,f'{length}-{shape}',f'{lang}-{length}-{shape}']:
    result[cls][key]=rows
   if lang!='ascii':
    for cls in ['nonascii',f'nonascii-{length}',f'nonascii-{length}-{shape}']:
     result[cls][key]=rows
  else:
   result[suite][key]=rows
   result[case][key]=rows
 for group,values in sorted(result.items(),key=lambda x:(-len(x[1]),x[0])):
  c,size,cpu,wall,f,h=n.summarize(values,noise)
  unit=[median(item[0] for item in rows)for rows in values.values()]
  print(f'{group:>24} {size:3} {cpu:+7.2%} {wall:+7.2%} {f:2} {h:2}  {math.expm1(min(unit)):+7.2%} {math.expm1(max(unit)):+7.2%}')
