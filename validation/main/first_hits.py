"""Count how often a borrowed first output requires a live-prefix refinement."""
from pathlib import Path
from collections import Counter,defaultdict
import sys,gzip,csv
path=Path(sys.argv[1])/'external'
col=defaultdict(Counter)
with gzip.open(Path(__file__).with_name('unseen-trace.tsv.gz'),'rt') as f:
    layout={r['case']:r['index'] for r in csv.DictReader(f,delimiter='\t')}
for line in (path/'index.tsv').read_text().splitlines():
    case,kind,n,k=line.split()
    if not layout[case].startswith('dense'):continue
    rules=(path/(case+'.rules')).read_text().splitlines()
    prefixes={s[:n] for s in rules for n in range(1,len(s)+1)}
    rules=set(rules)
    for doc in (path/(case+'.docs')).read_text().splitlines():
        counts=col[case.split('-')[1],k];counts['docs']+=1
        live=set()
        for ch in doc:
            counts['chars']+=1
            live={p+ch for p in live|{''} if p+ch in prefixes}
            hits=live & rules
            if hits:
                counts['accepts']+=1
                if max(map(len,hits)) < max(map(len,live)):
                    counts['refine']+=1
                break
for k,rec in sorted(col.items()):
    print(*k, *[f'{s}={rec[s]}' for s in ['docs','chars','accepts','refine']])
