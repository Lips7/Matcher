from summary import *
from pathlib import Path
for mode in ('head','final','isolated'):
    for p in 'natural-other natural-cjk rules-eval hold-eval fresh-eval confirm-eval novel-s novel-hold-s language-s'.split():
        if not (root/'runs'/f'{p}-{mode}.done').exists() and not (root/'results'/f'{p}-{mode}.txt').exists():continue
        sample,base,noise=read(p,mode)
        for lang in sorted({k.split('/')[1].split('-')[0] for k in sample}):
            d={k:v for k,v in sample.items() if k.startswith('external/'+lang+'-')}
            print(mode,p,lang, len(d), 'gCPU %.2f%% unit %.2f%%' % (100*n.summarize(d,noise)[2],100*n.cost_mix(d,base,replay=False)[0]))
