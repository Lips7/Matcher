"""Compute the expression opportunity table from sixth-round paired samples."""
from pathlib import Path
import os
os.chdir(Path(__file__).resolve().parents[1])
import csv,glob,collections as c,statistics as st,sys,math
t=c.defaultdict(list)
for f in glob.glob('sixth/package/validation/main/runs/*-stack6.tsv'):
 p=f.split('/')[-1].split('-stack6')[0]
 if p.startswith(('unseen','shift')):continue
 for v in csv.DictReader(open(f),delimiter='\t'):
  if v['side']=='0':continue
  doc,k=v['cell'].split('/')[1:]
  if '-' not in doc:continue
  a,w,kind=doc.split('-',2)
  g='mixed' if p.startswith('natural') else 'case' if p.startswith('novel') else 'languages' if p.startswith('language') else 'rules' if p=='rules-eval' else 'western'
  if g=='mixed':g='cjk' if a in ('zh','ja','ko') else 'stable' if a in ('ar','he','hi') else 'remap'
  t[(g,w,doc,k)].append(int(v['cpu_ns'])/int(v['passes'])/int(v['units_per_pass']))
ms={k:st.median(v) for k,v in t.items()}
ks=sorted({k[-1] for k in ms})
print(ks)
for w in ('short','medium','long'):
 print(w)
 all_cpu=sum(v for (g,b,d,k),v in ms.items() if b==w and not k.startswith('batch'))
 all_docs=sum(1 for (g,b,d,k),v in ms.items() if b==w and not k.startswith('batch'))
 print('cells',all_docs,'totalCPU',round(all_cpu))
 for g in sorted({k[0] for k in ms})+['all']:
  rows=[(d,k,v) for (h,b,d,k),v in ms.items() if b==w and (h==g or g=='all')]
  regs={k:[v for d,j,v in rows if j==k] for k in ks}
  print(g,len({d for d,j,v in rows}),round(100*sum(v for d,j,v in rows if not j.startswith('batch'))/all_cpu,1),*[round(st.mean(regs[k])) if regs[k] else '-' for k in ks])

