from pathlib import Path
import csv,sys,statistics as st,math
from collections import defaultdict
D=Path(__file__).resolve().parent
H=D.parent
sys.path.insert(0,str(H.parents[1]/'Matcher/scripts/perf'))
sys.path.insert(0,str(H.parent/'scripts/perf'))
import native_report as n
target=set()
for r in csv.DictReader(open(H/'results/explain/key-ids.tsv'),delimiter='\t'):
 if int(r['compiler.Group> as core'])>0:target.add('/'.join(r[k] for k in ('suite','case','query')))
flags={s for s in (D/'prior-repeats.txt').read_text().splitlines() if '/batch_' in s}
singleflags=set((D/'prior-repeats.txt').read_text().splitlines())-flags
assert len(flags)==38
groups=defaultdict(list)
print('Panel                       cells      CPU     wall  low high')
for p in sys.argv[1:] or ('flags','singles','batch','fresh','confirm','hold','rules'):
 plan=(D/(p+'.txt')).read_text().splitlines()
 aa,bb=(D/(p+'-'+m+'.tsv') for m in ('aa','trial'))
 if not bb.exists() or len(bb.read_text().splitlines())!=len(aa.read_text().splitlines()):
  print('pending',p)
  continue
 layout={}
 control,sample=(n.read(f,plan=layout) for f in (aa,bb))
 assert list(control)==plan and list(sample)==plan
 noise=n.drift(control)
 print(p,'drift',*(f'{math.expm1(v):.2%}' for v in noise))
 for cell,pairs in sample.items():
  c,w=map(st.median,zip(*pairs))
  d=n.direction(pairs,noise)
  suite,case,api=cell.split('/')
  row=(cell,c,w,d)
  mode='batch' if api.startswith('batch_') else 'single'
  groups[p].append(row)
  if p=='spot':
   group='prior' if cell in flags or cell in singleflags else 'new'
   groups['retest '+group].append(row)
   groups['retest '+group+' '+mode].append(row)
  if p=='flags':
   groups[p+' '+mode].append(row)
   groups[p+' '+mode+(' active' if cell in target else ' other')].append(row)
   if cell in flags or cell in singleflags:
    groups['repeat '+mode].append(row)
    groups['repeat '+mode+(' active' if cell in target else ' other')].append(row)
  if p in ('singles','batch','flags') and cell in target:
   groups['affected '+mode].append(row)
   groups['affected '+mode+' '+api].append(row)
   groups['affected suite '+suite].append(row)
  if p in ('fresh','confirm','hold','rules'):
   lang,size,fam=case.split('-',2)
   for suffix in [mode,'length '+size,'family '+fam,'API '+api, 'lang '+lang]:
    groups['external '+suffix].append(row)
  if d>0 or abs(c)>math.log(1.10):
   print(('higher' if d>0 else 'change'),p,cell,f'{math.expm1(c):+.2%}',f'{math.expm1(w):+.2%}',d)
for k in sorted(groups):
 rr=groups[k]; c,w=map(st.mean,list(zip(*rr))[1:3]);low=sum(r[3]<0 for r in rr);high=sum(r[3]>0 for r in rr)
 print(f'{k:36} {len(rr):4} {math.expm1(c):+8.2%} {math.expm1(w):+8.2%} {low:3} {high:3}')
