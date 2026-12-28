import re
from collections import defaultdict
from pathlib import Path
root=Path('/workspace/scratch/flow')
print('fixture','words','max_subscribers','max_targets','all_unconditional_buckets_8+','bytes',sep='\t')
for p in [root/'data/external',root/'confirm-log/work/data/external']:
  for f in sorted(p.glob('*-short-mixed*.rules')):
    cnt=defaultdict(list)
    for i,row in enumerate(f.read_text().splitlines()):
      for tok in re.split('[~&]',row):
        cnt[tok.replace('\\b','')].append((i%2,tok))
    print(f.stem,len(cnt),max(map(len,cnt.values())),max(len(set(x)) for x in cnt.values()),sum(len(x)>=8 and all('\\b' not in t for _,t in x) for x in cnt.values()),sum(map(len,cnt)),sep='\t')
