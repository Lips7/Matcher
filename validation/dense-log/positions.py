"""Read the two frozen corpus splits, reconstruct first ends and parallel steps."""
from pathlib import Path
from sys import argv
root=Path(argv[1])
words=(root/'en-128.txt').read_bytes().splitlines()
width=max(map(len,words))
assert len(words)==128
print('split','doc','length','first_start','first_end','prefix_hit','lane','steps',sep='\t')
for split in ('dev','holdout'):
 for i,text in enumerate((root/split/'en-long.txt').read_bytes().splitlines()):
  stride=(len(text)-width+1)//6
  length=len(text)-5*stride
  def hits(b):
   return [(pos+len(w),pos) for w in words if (pos:=b.find(w))>=0]
  first=min(hits(text))
  race=min((e,j) for j in range(6) for e,_ in hits(text[j*stride:j*stride+length]))
  print(split,i,len(text),min(x[1] for x in hits(text)),first[0],int(first[0]<=16),race[1],race[0],sep='\t')
