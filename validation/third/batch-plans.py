from pathlib import Path
import random
rng=random.Random(393)
for source in ['ascii','mixed','ordinary','real']:
 cases=[]
 for l in Path(source+'.txt').read_text().splitlines():
  case,api=l.rsplit('/',1)
  if source=='real' and (not case.endswith('short') or not case.split('/')[1].split('-')[0] in ['zh','ja','ko']):continue
  if source=='mixed' and api not in ('is_match','find'): continue
  if source=='ordinary' and (not case.startswith('external/en-')):continue
  if api=='is_match':cases.append(case+'/batch_find_any')
  cases.append(case+'/batch_'+api.removesuffix('_into'))
 rng.shuffle(cases)
 Path(source+'-probe.txt').write_text('\n'.join(cases)+'\n')
