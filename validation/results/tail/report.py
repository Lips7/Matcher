from pathlib import Path
import sys
from collections import defaultdict
sys.path.insert(0,str(Path(__file__).resolve().parents[2]))
from check import emit, load
for name in ('char-tail','boolean'):
    print(name, 'fixtures, cells, CPU, wall, lower, higher')
    by=defaultdict(list)
    for p in ('norms-fold','head-cost','lang-mapping','scripts','fresh-map','confirm-map'):
        if '--pilot' in sys.argv:
            from check import root
            file=root/'runs'/(p+'-tail-'+name+'.log')
            if not file.exists() or len(file.read_text().splitlines())<=len((root/'plans'/(p+'.txt')).read_text().splitlines()):continue
        cells,d=load(p,'tail-'+name,'tail-aa')
        for c,v in cells.items():
            suite,case,api=c.split('/')
            mode='batch' if api.startswith('batch_') else 'single'
            panel='external' if p in ('fresh-map','confirm-map') else p
            row=(c,v,d)
            by[panel+' '+mode].append(row)
            by[panel+' '+api].append(row)
            if panel in ('head-cost','norms-fold'):
                by[panel+' suite '+suite].append(row)
                if case in ('zh-short-normalize','han-compound-32','shift-pair','zh-long-normalize'):
                    by['case '+case].append(row)
                for tag in ['han-fold','cyrillic-fold','ascii-fold','normalize-ascii-short']:
                    if case.startswith(tag):by['tag '+tag].append(row)
            if panel=='external':by['ext '+case.split('-',2)[2]].append(row)
            if panel=='lang-mapping':by['lang '+case.split('-')[0]].append(row)
    for k,rows in sorted(by.items()):emit(k,rows)
