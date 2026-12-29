"""Reuse the short mixed-case fixtures with NONE rules only."""
from pathlib import Path
from random import Random
import sys
source=Path(sys.argv[1])/'external'
dest=Path(sys.argv[2])/'external'
dest.mkdir(exist_ok=True,parents=True)
index=[]
for line in (source/'index.tsv').read_text().splitlines():
 case,family,n,m=line.split()
 if '-short-' not in case: continue
 index.append(f'{case}\texpression\t{n}\t{m}\n')
 for suffix in ('.rules','.docs'):
  target=dest/(case+suffix)
  if not target.exists(): target.symlink_to((source/target.name).resolve())
(dest/'index.tsv').write_text(''.join(index))
