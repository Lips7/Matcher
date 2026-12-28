import sys, statistics, math
from collections import defaultdict
from pathlib import Path
sys.path.insert(0,'scripts/perf')
from native_report import read,summarize
for path in sys.argv[1:]:
    groups = defaultdict(dict)
    for cell,pairs in read(Path(path)).items():
        suite,case,query=cell.split('/')
        mode='build' if query=='build' else ('batch' if 'batch_' in query else 'serial')
        groups[suite,mode][cell]=pairs
    for (suite,mode),rows in groups.items():
        n,count,cpu,wall,_,_=summarize(rows,(0,0))
        faster=sum(all(c<0 for c,w in pairs) for pairs in rows.values())
        slower=sum(all(c>0 for c,w in pairs) for pairs in rows.values())
        worst=max(math.expm1(statistics.median(c for c,w in pairs)) for pairs in rows.values())
        print(Path(path).name,suite,mode,n,count,f'{cpu:+.2%}',f'{wall:+.2%}',faster,slower,f'{worst:+.2%}',sep='\t')
