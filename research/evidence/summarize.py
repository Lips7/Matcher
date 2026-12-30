"""Verify model totals against the frozen oracle and group logical operations."""
import csv,sys,hashlib
from collections import Counter,defaultdict
from pathlib import Path
def read(path):
    return list(csv.DictReader(Path(path).open(),delimiter='\t'))
src,oracle=map(Path,sys.argv[1:])
observed=read(src)
expected={r['name']:r for r in read(oracle) if r["variant"] in ('mixed','normalize')}
merged=defaultdict(Counter)
groups=defaultdict(Counter)
for row in observed:
    name,mode,kind=[row.pop(k) for k in ('name','mode','class')]
    family,band,scale,_=name.split('-')
    counts=Counter({k:int(v) for k,v in row.items()})
    assert (kind=="stream")==bool(counts["eligible"])
    assert counts['hit']+counts['miss']==counts['rows']
    assert counts['source']+counts['skipped']<=counts['bytes']
    merged[name].update(counts)
    for split in ['all',band]:
        counts['buckets']=1
        groups[mode,kind,split].update(counts)
assert set(merged)==set(expected),(set(expected)-set(merged))
for name,count in merged.items():
    truth=expected[name]
    for actual,key in (('hit','hits'),('rows','rows'),('start','first_start_bytes')):
        assert count[actual]==int(truth[key]),(name,actual,key,count[actual],truth[key])
print('verified vocabulary-length cells',len(merged),'oracle',hashlib.sha256(oracle.read_bytes()).hexdigest())
fields=['buckets']+list(observed[0])
print('mode class length',*fields)
for mode in ['mixed','normalize']:
    for kind in ['stream','fallback']:
        for split in ['all','short','medium','long']:
            counts=groups[mode,kind,split]
            print(mode,kind,split,*[counts[k] for k in fields])
