import sys
from pathlib import Path
import os
root=Path(__file__).resolve().parent/sys.argv[1]
sys.path.insert(0,str(root))
from summary import report
for v in sys.argv[2:]:
    print(v)
    for label,panels in [('varied','novel-s novel-b novel-hold-s novel-hold-b'),('prose','held-gtk held-git held-jni held-pyo held-vim'),('other','natural-other natural-cjk language-s')]:
        done=' '.join(p for p in panels.split() if (root/'runs'/f'{p}-{v}.done').exists())
        if not done: continue
        print(label,done)
        report(label,done,v)
        if label=='varied':
            for w in ('short','medium','long'):
                report(w,done,v,select=lambda k:f'-{w}-' in k)
