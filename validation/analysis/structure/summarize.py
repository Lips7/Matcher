"""Pool offline document counts and saved CPU medians by structural eligibility."""
from pathlib import Path
from statistics import median
from collections import Counter,defaultdict
import csv
root=Path(__file__).resolve().parent
data={}
groups=defaultdict(Counter)
with (root/'rows.tsv').open() as f:
    for line in csv.DictReader(f,delimiter='\t'):
        name=line.pop('name')
        metrics=Counter({k:int(v) for k,v in line.items()})
        data[name]=metrics
        if name.startswith('held-'):
            groups['software']+=metrics
            continue
        groups['ordinary']+=metrics
        if '-case' in name:groups['case']+=metrics
        if '-case' in name and metrics['foldOK']:groups['casefold']+=metrics
        if '-head' in name or '-tail' in name:groups['natural']+=metrics
        if metrics['masks'] and metrics['counted']:groups['paired']+=metrics
names='sets docs hits skipped live activeRows oneSinkHits twoSinkHits manySinkHits rawChecks badRaw edgeChecks badEdge approved countVisits vetoVisits oldOR newOR touched true seedHits nominees triggerMiss winners winningFacts none firstWrites secondWrites vetoOnlyHits'.split()
print('family',*names)
for family,c in sorted(groups.items()):print(family,*(c[k] for k in names))
samples=defaultdict(list)
for panel in 'natural-other natural-cjk novel-s novel-hold-s language-s fresh-eval confirm-eval hold-eval rules-eval'.split():
    with (root.parents[1]/'ninth'/'integration'/'runs'/f'{panel}-joint9.tsv').open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            suite,fixture,method=row['cell'].split('/')
            if method not in ('match_ids_into','find_all_into') or row['side']!='1':continue
            lang,width,kind=fixture.split('-',2)
            samples[fixture,width,method].append(int(row['cpu_ns'])/int(row['passes'])/int(row['units_per_pass']))
assert len(samples)==774 and {len(v) for v in samples.values()}=={16}
print('method width cells masks paired pairedCase total_ns masks_ns paired_ns pairedCase_ns')
for api in ('match_ids_into','find_all_into'):
    for width in ('short','medium','long','all'):
        groups=Counter()
        for (name,w,method),v in samples.items():
            if api!=method or width not in (w,'all'):continue
            c=data[name]
            cost=median(v)
            for k,ok in zip(('all','masks','paired','pairedCase'),
                            (True,c['masks'],c['masks'] and c['counted'],c['masks'] and c['counted'] and '-case' in name)):
                if ok:groups[k]+=1;groups[k+'_ns']+=cost
        print(api,width,*(round(groups[k]) for k in ('all','masks','paired','pairedCase','all_ns','masks_ns','paired_ns','pairedCase_ns')))
