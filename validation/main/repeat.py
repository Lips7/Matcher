from pathlib import Path
from summary import root, read,n
from statistics import median
import sys
for p in sys.argv[1:]:
    sample,base,noise = read(p,'head')
    chosen=[]
    for key,values in sample.items():
        if n.direction(values,noise)==1 or (min(v[0] for v in values)>.075 and median(v[1] for v in values)>.07):
            chosen.append(key)
    if chosen:
        (root/'plans'/f'{p}-repeat.txt').write_text(''.join(k+'\n' for k in sorted(chosen)))
        print(p,len(chosen))
