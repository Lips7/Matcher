from pathlib import Path
import json,hashlib,csv
D=Path(__file__).resolve().parent
B=D.parents[1]/'batchlab'
with (D/'builds.tsv').open('w') as f:
 print('binary','sha256','engine_fresh','bench_fresh','opt-level','debug_assertions',sep='\t',file=f)
 for v in ('key-ids','dispatch'):
  k='profile-horizon-'+v
  recs=[json.loads(s) for s in (B/(k+'.json')).read_text().splitlines()]
  engine,bench=[r for r in recs if r.get('target',{}).get('name') in ('matcher_rs','profile') and r['target']['kind'] in (['lib'],['bench'])]
  assert engine['profile']['opt_level']==bench['profile']['opt_level']=='3'
  assert not engine['profile']['debug_assertions'] and not bench['profile']['debug_assertions']
  print(k,hashlib.sha256((B/k).read_bytes()).hexdigest(),engine['fresh'],bench['fresh'],engine['profile']['opt_level'],engine['profile']['debug_assertions'],sep='\t',file=f)
