from pathlib import Path
from random import Random
from hashlib import sha256
import sys
from collections import defaultdict
src=Path(sys.argv[1])
d=Path(__file__).resolve().parent
out=d/'vocab/external';out.mkdir(parents=True,exist_ok=True)
labels=[];checks=[];plans=defaultdict(list)
def write(name,b):
 (out/name).write_bytes(b)
 checks.append(sha256(b).hexdigest()+'  '+name)
for lang in 'zh ja ko hi he el ar ru'.split():
 for freq in ['head','tail']:
  for n in [256,2048]:
   word=(src/f'mine/short/external/{lang}-short-{freq}{n}.rules').read_bytes()
   for size in ['short','medium','long']:
    docs=(src/f'third/data/external/{lang}-common-{size}.docs').read_bytes()
    k=f'{lang}-{size}-{freq}{n}'
    write(k+'.docs',docs);write(k+'.rules',word)
    labels.append(f'{k}\tliteral\t{len(docs.splitlines())}\t{n}')
    for op in ['is_match','find','match_ids_into','find_all_into']:
     key='pilot' if (op in ('is_match','find_all_into')) else 'further'
     plans[key].append(f'external/{k}/{op}')
     plans['batch'].append(f'external/{k}/batch_{op.removesuffix("_into")}')
    if size=='short':plans['build'].append(f'external/{k}/build')
write('index.tsv', ('\n'.join(labels)+'\n').encode())
(d/'vocab.sha256').write_text('\n'.join(checks)+'\n')
for name,rows in plans.items():
 Random(86100).shuffle(rows)
 (d/'plans'/f'vocab-{name}.txt').write_text('\n'.join(rows)+'\n')
