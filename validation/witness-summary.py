"""Reweight both orientations using the same direct run baseline and test source coverage."""
from pathlib import Path
import csv
import native_report as n
root=Path(__file__).resolve().parent
direct=root/'contracts/runs'
swapped=root/'reverse/runs'
groups={'main':'natural-other natural-cjk fresh-eval confirm-eval hold-eval rules-eval language-s novel-s novel-hold-s',
        'mixed':'novel-s novel-hold-s','natural':'natural-other natural-cjk','rules':'rules-eval language-s',
        'western':'fresh-eval confirm-eval hold-eval','frequent':'books-fr books-es books-de',
        'infrequent':'vocab-fr vocab-es vocab-de','held':'held-git held-gtk held-pyo held-vim held-jni','words':'unseen'}
def signature(path):
 rows={}
 with path.open() as f:
  for r in csv.DictReader(f,delimiter='\t'):
   v=r['proof'],r['units_per_pass']
   assert rows.setdefault(r['cell'],v)==v
 return rows
samples={}
for plan in sorted((root/'reverse/plans').glob('*.txt')):
 p=plan.stem
 aa=n.read(direct/(p+'-aa.tsv'))
 clocks={}
 orig=n.read(direct/(p+'-source12.tsv'),baselines=clocks)
 other=n.read(swapped/(p+'-aa.tsv'))
 rev=n.read(swapped/(p+'-views11.tsv'))
 assert set(rev)==set(other)==set(plan.read_text().splitlines())
 old=signature(direct/(p+'-source12.tsv'))
 assert {k:old[k] for k in rev}==signature(swapped/(p+'-views11.tsv'))
 d0=n.drift(aa)
 d1=n.drift(other)
 for k,raw in rev.items():
  from_batch=k.endswith('/batch_is_match')
  if from_batch and p.endswith('-eval'):continue
  assert from_batch or k.endswith('/is_match')
  corrected=[(-a,-b) for a,b in raw]
  samples[p,k]=(orig[k],corrected,clocks[k],n.direction(orig[k],d0),n.direction(corrected,d1))
def sources(tags,batch):
 for t in tags.split():
  if batch:
   if t.endswith('-s'):t=t[:-2]+'-b'
   elif t.endswith('-eval'):t=t[:-5]+'-batch'
   elif t.startswith('natural-') or t=='unseen':t+='-batch'
  yield t
# Static model, not dynamic route tracing. The original census applies
# eligibility and the maximum source length to up to eight rows per set.
coverage={row['name']:row for row in csv.DictReader((root/'analysis/early/coverage.tsv' if (root/'analysis').exists() else root/'early/coverage.tsv').open(),delimiter='\t')}
def eligible(key):
 row=coverage.get(key.split('/')[-2])
 return row is not None and int(row['eligible'])>0
print('mode group cells cpuBA cpuAB wallBA wallAB unitBA unitAB replayBA replayAB twiceDown twiceUp')
for batch in [False,True]:
 def show(name,tags,test=lambda k:True):
  panels=set(sources(tags,batch))
  s={k:r for (p,k),r in samples.items() if p in panels and k.endswith('/batch_is_match')==batch and test(k)}
  if name=='main':assert len(s)==387
  if not s:return
  base={k:r[2] for k,r in s.items()}
  a,b=({k:r[i] for k,r in s.items()} for i in (0,1))
  vals=[n.summarize(d,(0,0))[2:4]+(n.cost_mix(d,base,replay=False)[0],n.cost_mix(d,base,replay=True)[0]) for d in (b,a)]
  print('batch' if batch else 'single',name,len(s),*(f'{x:+.2%}' for pair in zip(*vals) for x in pair),*(sum(r[3]==r[4]==v for r in s.values()) for v in (-1,1)))
 for name,tags in groups.items():
  show(name,tags)
  for width in ['short','medium','long']:
   show(name+'-'+width,tags,lambda k:f'-{width}-' in k)
 show('omit-mixed',' '.join(t for t in groups['main'].split() if not t.startswith('novel')))
 show('omit-de',groups['main'],lambda k:not k.startswith('external/de-'))
 for width in ('short','medium'):
  for status in (True,False):
   show(('potential-' if status else 'other-')+width,groups['main'],lambda k:f'-{width}-' in k and eligible(k)==status)
  show('potential-outside-mixed-'+width,' '.join(t for t in groups['main'].split() if not t.startswith('novel')),lambda k:f'-{width}-' in k and eligible(k))
