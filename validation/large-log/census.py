from collections import defaultdict, Counter
from pathlib import Path
def win(word):
 return [(int.from_bytes(word[i:i+4],"little")) for i in range(max(1,len(word)-3))]
def row(x): return ((x*(0x9e3779b9<<8))&0xffffffff)>>19
def bit(x): return 1<<((x>>24)&31)
def inspect(name, patterns, texts):
 freq=Counter()
 for w in patterns:
  if len(w)<4:continue
  for x in win(w):
   freq[row(x)] +=1
   freq[row(x>>8)] +=1
 masks=defaultdict(int); buckets=defaultdict(list)
 for w in sorted(patterns):
  i,x=min(enumerate(win(w)), key=lambda ix:(freq[row(ix[1])]+freq[row(ix[1]>>8)])*(1+len(buckets[row(ix[1])])))
  masks[row(x)]|= bit(x) if len(w)>3 else 0xffffffff
  buckets[row(x)].append((i,x,w))
 def candidate(x):return masks[row(x)] & bit(x)
 total=sum(map(len,patterns))
 checks=sum(len(buckets[row(x)]) for w in patterns for x in win(w) if candidate(x))
 density=(checks-len(patterns))/total
 counts=Counter()
 for text in texts:
  debt=0;fallback=False
  for n,x in enumerate(win(text)):
   counts['bytes']+=1
   if candidate(x):
    counts['cands']+=1
    bucket=buckets[row(x)]
    debt=max(n,debt)+8*len(bucket)
    if debt>n+64: fallback=True
    counts['checked']+=len(bucket)
    for i,y,w in bucket:
     if (x==y or (len(w)==3 and x&0xffffff==y)):counts['anchors']+=1
     if n>=i and text.startswith(w,n-i): counts['hits']+=1
   if fallback: counts['fallback']+=1
 print(f'{name:18} {len(patterns):5} gate={density:7.3f} '+' '.join(f'{k}={counts[k]/counts["bytes"]:7.2%}' for k in ['cands','checked','anchors','hits','fallback']),flush=True)
corpus=Path('/workspace/scratch/recover-panel/target/bench-data')
def data(k):return (corpus/f'{k}.txt').read_bytes().splitlines()
for k in [1024,4096]:
 inspect('en',data(f'en-{k}'),data('dev/en-long'))
 for size,en,zh in [('short','bank','zh-short'),('long','en-long','zh-long')]:
  inspect(f'mixed-{size}',data(f'en-{k}')+data(f'zh-{k}'),list(map(lambda a,b:a+b' '+b,data(f'dev/{en}'),data(f'dev/{zh}'))))
for root in ['data','confirm-log/work/data']:
 for f in Path('/workspace/scratch/flow',root,'external').glob('*-long-large.rules'):
  inspect(f.stem,f.read_bytes().splitlines(),f.with_suffix('.docs').read_bytes().splitlines())
