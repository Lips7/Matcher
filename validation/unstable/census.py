from pathlib import Path
from collections import defaultdict, Counter
import hashlib
S=Path('/workspace/scratch')
D=Path(__file__).resolve().parent
M=(D/'tree/matcher_rs/process_map/NORMALIZE.txt').read_text()
keys=dict(l.split('\t',1) for l in M.split('\n') if l)
print('normalization map',len(keys),'keys,',sum(not v for v in keys.values()),'deletions,',sum(any(c in keys for c in v) for v in keys.values()),'unstable replacements')
corpora={'natural':'rethink/mine/compounds','alt':'rethink/mine/data','rules':'horizon/scope-log/ordinary','hold':'horizon/hold/data','fresh':'flow/data','confirm':'flow/confirm-log/work/data','cross':'rethink/lanes/crossdata','variety':'horizon/early/variety','novel':'continuum/unstable/novel'}
for key,src in corpora.items():
 p=S/src/'external'
 if not p.is_dir():continue
 cases=defaultdict(list)
 seen=set()
 changed=set()
 for l in (p/'index.tsv').read_text().splitlines():
  case,kind,n,k=l.split('\t')
  if kind!='mixed':continue
  raw=(p/f'{case}.rules').read_bytes()
  h=hashlib.sha256(raw).hexdigest()
  seen.add(h)
  rules=raw.decode().splitlines()
  unstable=sum(any(c in keys for c in r) for r in rules[::2])
  cases[case.split('-')[0]].append((case,unstable))
  if unstable:changed.add(h)
 print(key,'mixed fixtures',sum(map(len,cases.values())),'distinct rulesets',len(seen),'unstable',len(changed))
 for lang,rows in sorted(cases.items()):
  if not any(u for _,u in rows):continue
  print(' ',lang,'changed',sum(bool(u) for _,u in rows),'/',len(rows),'raw rule range',min(u for _,u in rows),max(u for _,u in rows),'selected',','.join(k for k,u in rows if u and '-short-' in k))
