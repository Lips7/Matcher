"""Keep slower cases visible, with fixture and API counts and cost effects."""
from collections import defaultdict
from statistics import median
from math import expm1
from summary import read,panels,n,root
def percent(seq):return expm1(median(seq))
def show(panels,variant,filtering):
    flagged = []
    for label,groups in panels.items():
        for p in groups.split():
            if not (root/'runs'/f'{p}-{variant}.tsv').exists():continue
            sample,base,drift=read(p,variant)
            for key,values in sample.items():
                cpu,wall = map(percent,zip(*values))
                direct=n.direction(values,drift)
                if filtering and direct!=1:continue
                flagged.append((cpu,wall,direct,p,key))
    print(f'{variant}: {len(flagged)} cells')
    for cpu,wall,direct,p,key in sorted(flagged,reverse=True):
        print(f'{cpu:+8.2%} {wall:+8.2%} {direct:2d} {p} {key}')
if __name__=='__main__':
    show(panels,'isolated',True)
    show(panels,'final',True)
    show(panels,'head',True)
    repeated={p:p for p in (f.stem for f in (root/'plans').glob('*-repeat.txt'))}
    show(repeated,'head',False)
    verified={p:p for p in (f.stem for f in (root/'plans').glob('*-check.txt'))}
    show(verified,'final',False)
    show(verified,'isolated',False)
    show({'medium':'natural-other-mediumconfirm natural-cjk-mediumconfirm'},'isolated',False)
