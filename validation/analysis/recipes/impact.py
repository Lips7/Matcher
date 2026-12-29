"""Structural coverage from the sampled event trace, no worker invocation."""
import csv
from collections import Counter,defaultdict
from pathlib import Path
root=Path(__file__).resolve().parent
cases=defaultdict(Counter)
peaks=Counter()
with (root/'../structure/rows.tsv').open() as f:
    for r in csv.DictReader(f,delimiter='\t'):
        name=r.pop('name')
        c=Counter({k:int(v) for k,v in r.items()})
        lang,width,band=name.split('-',2)
        if not c['masks']:continue
        fam='software' if lang=='held' else 'case' if '-case' in name else 'other'
        cells=[(fam,'all')]
        if fam!='software':
            cells.extend([(fam,width),('ordinary',width),('ordinary','all')])
        for k in cells:
            cases[k]+=c
            peaks[k]=max(peaks[k],c['facts'])
names='sets docs activeRows approved countVisits vetoVisits touched true nominees winners winningFacts onlyVeto facts'.split()
print('family width',*names,'peakFacts peakProofB')
for (family,width),c in sorted(cases.items()):
    hi=peaks[family,width]
    print(family,width,*(c[k] for k in names),hi,hi*12)
