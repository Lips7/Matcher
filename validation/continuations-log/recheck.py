import sys,math,statistics
from pathlib import Path
from native_report import read,drift,direction
root=Path(__file__).parent
name=sys.argv[1]
for stem in sys.argv[2:]:
    plan={}
    aa=read(root/f'{stem}-aa.tsv',plan=plan)
    ab=read(root/f'{stem}-{name}.tsv',plan=plan)
    noise=drift(aa)
    bad=[]
    for k,v in ab.items():
        q=statistics.median(x[0] for x in v)
        if (q>math.log(1.08) and direction(v,noise)>0) or q>math.log(1.12):
            bad.append(k)
    print(stem,len(bad))
    if bad:
        (root/f'{stem}-check.txt').write_text(''.join(k+'\n' for k in bad))
