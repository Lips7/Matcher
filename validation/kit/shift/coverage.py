from pathlib import Path
from collections import Counter,defaultdict
import sys
root=Path(sys.argv[1])/'external'
cols=defaultdict(list)
for r in sorted(root.glob('*-short-*.rules')):
    w=r.read_text().splitlines()
    cols[r.stem.split('-')[0]].append((len(set(''.join(w))),len(set(x[0].encode()[0] for x in w)), ''.join(map(str,sorted(set(len(c.encode()) for x in w for c in x))))))
for lang,rows in sorted(cols.items()):print(lang,rows)
