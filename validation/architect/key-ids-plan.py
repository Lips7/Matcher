from pathlib import Path
import random
A=Path(__file__).resolve().parent
H=A.parent
for panel, folder in [('regular',A/'data'),('extra',H/'results/unseen/data'),('late',H/'hold/data')]:
 samples=[]
 for row in (folder/'external/index.tsv').read_text().splitlines():
  case,kind,*_=row.split('\t')
  if kind=='normalize' and case.rsplit('-',1)[-1] in ('norm','midrank','infrequent'):
   samples.append('external/'+case)
 assert len(samples)=={'regular':54,'extra':24,'late':9}[panel]
 for prefix,apis in [('key',('find','match_ids_into')),('keybatch',('batch_find','batch_match_ids'))]:
  plan=[sample+'/'+api for sample in samples for api in apis if prefix=='key' or '-short-' not in sample]
  random.Random(494).shuffle(plan)
  (A/f'{prefix}-{panel}.txt').write_text('\n'.join(plan)+'\n')
plan=[]
for p in ['singles','matrix-direct','batch']:
 for name in (H/f'plans/{p}.txt').read_text().splitlines():
  fixture,api=name.rsplit('/',1)
  if ('norm' in fixture or 'fold' in fixture) and api in ('find','match_ids_into','batch_find','batch_match_ids'):
   plan.append(name)
assert len(plan)==len(set(plan))
random.Random(647).shuffle(plan)
(A/'key-builtin.txt').write_text('\n'.join(plan)+'\n')
