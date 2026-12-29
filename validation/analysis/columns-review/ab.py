"""Rescore existing columns12 pairs by suspected dense-index route. No new timing."""
from pathlib import Path
from statistics import median
import sys,csv,math,collections
sys.path.insert(0,'/workspace/Matcher/scripts/perf')
import native_report as n
base=Path(__file__).resolve().parent.parent
root=base/'automata'/'runs'
with (base.parent/'eleventh'/'stream-review'/'routes.tsv').open() as f:
 routes={r['name']:r for r in csv.DictReader(f,delimiter='\t')}
rows={}
for path in sorted(root.glob('*-columns12.tsv')):
 panel=path.name.removesuffix('-columns12.tsv')
 plan={};clocks={}
 aa=n.read(root/f'{panel}-aa.tsv',plan=plan)
 sample=n.read(path,plan=plan,baselines=clocks)
 assert sample.keys()==aa.keys()
 noise=n.drift(aa)
 for key,pairs in sample.items():
  name=key.split('/')[1]; method=key.split('/')[-1].split('@')[0];api=method.removeprefix('batch_').removesuffix('_into')
  mode=('batch' if method.startswith('batch_') else 'single')+('' if api in ('match_ids','find_all') else 'Early')
  if mode.startswith('batch') and panel.endswith('-eval'):continue
  route=routes.get(name,{})
  rows[panel,key]=(name,mode,route,pairs,clocks[key],n.direction(pairs,noise))
def report(label,pick,modes=('single','batch')):
 for m in modes:
  group={k:it for (p,k),it in rows.items() if it[1]==m and pick(p,it[0],it[2])}
  if not group:continue
  sample={k:r[3] for k,r in group.items()}
  clocks={k:r[4] for k,r in group.items()}
  f,c,cpu,wall,*_=n.summarize(sample,(0,0))
  unit,uwall,largest,share=n.cost_mix(sample,clocks,replay=False)
  rp,rwall,*_=n.cost_mix(sample,clocks,replay=True)
  flags=collections.Counter(r[5] for r in group.values())
  lo=sum(all(x[0]<0 for x in r[3]) for r in group.values())
  hi=sum(all(x[0]>0 for x in r[3]) for r in group.values())
  print(f'{label:22} {m:11} {f:3} {c:4} {cpu:+7.2%} {wall:+7.2%} {unit:+7.2%} {rp:+7.2%} {flags[-1]:3} {flags[1]:3} {lo:3} {hi:3}')
print('family mode fixtures calls CPU wall unitCPU replayCPU AA-lo AA-hi sameCPU-lo sameCPU-hi')
for title,names in {
 'Greek+Rus tail128':'el-long-tail128 ru-long-tail128',
 'Greek+Rus head128':'el-long-head128 ru-long-head128',
 'Greek+Rus head512':'el-long-head512 ru-long-head512',
 'Ko long tail512':'ko-long-tail512',
 'Ko long tail2048':'ko-long-tail2048',
 'Ko long head2048':'ko-long-head2048',
 'Greek long tail2048':'el-long-tail2048',
 'Sparse long old':'el-long-tail128 ru-long-tail128 ko-long-tail512 ko-long-tail2048',
 'JNI+PyO3 mix128':'held-jni-mix128 held-pyo-mix128'}.items():report(title,lambda p,x,r:x in names.split())
full=('single','batch','singleEarly','batchEarly')
for suffix in ['localized','exceptions','choices','case24','case128','case512']:
 report('long '+suffix,lambda p,x,r:x.endswith('-long-'+suffix) and int(r['admit']))
for title,pat in [('cases','novel'),('ordinary','rules'),('natural','natural'),('held','held'),('books','books'),('rare books','vocab'),('extra langs','language'),('unseen','unseen')]:
 report(title,lambda p,x,r:p.startswith(pat),full)
 for w in ('short','medium','long'):
  report(title+' '+w,lambda p,x,r:p.startswith(pat) and '-'+w+'-' in x)
for pfx in ('fresh','confirm','hold'):
 report(pfx,lambda p,x,r:p.startswith(pfx),full)
def main(p):
 return p.split('-')[0] in ('fresh','hold','confirm','natural','language','novel','rules')
report('balanced full',lambda p,x,r:main(p),full)
report('no case variety',lambda p,x,r:main(p) and not p.startswith('novel'),full)
report('no short',lambda p,x,r:main(p) and '-short-' not in x,full)
report('no case or short',lambda p,x,r:main(p) and not p.startswith('novel') and '-short-' not in x,full)
report('nonDfa control',lambda p,x,r:main(p) and r.get('route')=='nonDfa',full)
report('known admitted',lambda p,x,r:main(p) and int(r.get('admit',0)),full)
report('known no cases',lambda p,x,r:main(p) and int(r.get('admit',0)) and not p.startswith('novel'),full)
for a,b in [(0,.01),(.01,.05),(.05,.10),(.10,1.1)]:
 report(f'density {a}-{b}',lambda p,x,r:main(p) and int(r.get('admit',0)) and a<=int(r['accept'])/int(r['bytes'])<b,full)
with (base/'columns-review'/'detail.tsv').open('w') as f:
 print('panel fixture mode api route admit accept bytes CPU wall flag'.replace(' ','\t'),file=f)
 for (p,k),(x,m,r,pairs,clock,flag) in sorted(rows.items()):
  cpu,wall=map(median,zip(*pairs))
  print(p,x,m,k.split('/')[-1],r.get('route',''),r.get('admit',''),r.get('accept',''),r.get('bytes',''),round(100*math.expm1(cpu),2),round(100*math.expm1(wall),2),flag,sep='\t',file=f)
