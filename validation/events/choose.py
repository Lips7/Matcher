import csv,hashlib
from pathlib import Path
from collections import defaultdict
routes={r['name']:r for r in csv.DictReader(open('../frontier/actual-7859a5c6.tsv'),delimiter='\t') if r['worker']=='watch19'}
suites={r['name']:r for r in csv.DictReader(open('../../twentyfourth/facts/model.tsv'),delimiter='\t')}
cells=defaultdict(list)
for panel in ('natural-other','natural-cjk','language-s','novel-hold-s'):
    for key in Path('../earliest/plans/'+panel+'.txt').read_text().splitlines():
        _,name,op=key.split('/')
        assert op=='find'
        r=routes[name];s=suites[name]
        shape='cut' if int(r['cut']) else 'no-cut'
        cells[s['width'],s['family'],shape].append((panel,name,op,r['all_docs']))
for k,vals in sorted(cells.items()):
    for v in sorted(vals,key=lambda row:hashlib.sha256(row[1].encode()).digest())[:2 if k[-1]=='cut' else 1]: print(*v,sep='\t')
