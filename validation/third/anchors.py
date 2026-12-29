"""Independent x86 VBMI census of selected four-byte anchors in eight panels.
These dictionaries have 32/88/96 words, no all-ASCII literals, and no triples.
"""
from collections import Counter,defaultdict
from pathlib import Path
from math import prod
def windows(word):return [int.from_bytes(word[i:i+4],'little') for i in range(len(word)-3)]
def row(x):return ((x*(0x9e3779b9<<8))&0xffffffff)>>19
def hash16(x):
 a,b,c,d=x.to_bytes(4,'little')
 return [(p-2*q)%64 for p,q in [(a,b),(b,c),(c,a),(c,d),(d,b),(d,a)]]
def inspect(file):
 words=sorted(file.read_bytes().splitlines())
 lead_count=len({word[0] for word in words})
 assert not any(w.isascii() for w in words) and all(4<=len(w)<=64 for w in words) and 17<=len(words)<=100
 freq=Counter(); masks=defaultdict(int);bucket=Counter()
 for word in words:
  for x in windows(word):
   freq[row(x)]+=1; freq[row(x>>8)]+=1
 tables=[[0]*64 for i in range(6)];free=0
 for w in words:
  x=min(windows(w),key=lambda x:(freq[row(x)]+freq[row(x>>8)])*(1+bucket[row(x)]))
  masks[row(x)]|=1<<((x>>24)&31);bucket[row(x)]+=1
  h=hash16(x);once=twice=0;free=free or 255
  for t,i in zip(tables,h):
   twice|=once&t[i];once|=t[i]
  best=(twice&free) or (once&free) or free
  bit=best&-best;free^=bit
  for t,i in zip(tables,h):t[i]|=bit
 cost=sum(prod(sum(bool(x&(1<<bit)) for x in t) for t in tables) for bit in range(8))
 checks=sum(bucket[row(x)] for w in words for x in windows(w) if masks[row(x)]&(1<<((x>>24)&31)))-len(words)
 n=sum(map(len,words))
 gate='accepted'
 if checks>n//8:gate='bucket'
 if cost>=64**6//48:gate='masks'
 v2='lead' if lead_count==1 and len(words)>64 else gate
 print(file.stem[:-6],len(words),lead_count,round(checks/n,5),round(cost/64**6,5),gate,v2,sep='\t')
print('dictionary','terms','leads','excess_checks','estimated','v1','v2',sep='\t')
for f in sorted(Path('data/external').glob('??-*-short.rules')):
 if f.stem.split('-')[1] in ['common','mid','rare']: inspect(f)
