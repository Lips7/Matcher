"""Stack6 cost carried by the potentially affected single API cells. No row timings."""
from pathlib import Path
from argparse import ArgumentParser
import csv,statistics,collections
p=ArgumentParser(description=__doc__)
p.add_argument('--runs',type=Path,required=True)
p.add_argument('--counts',type=Path,default=Path(__file__).resolve().with_name('case-count.txt'))
a=p.parse_args()
active={}
for row in a.counts.read_text().splitlines()[1:34]:
    lang,_,eligible,*_=row.split()
    active[lang]=eligible=='1'
assert len(active)==33 and sum(active.values())==27
samples=collections.defaultdict(list)
for panel in ('novel-s','novel-hold-s'):
    with (a.runs/(panel+'-stack6.tsv')).open() as stream:
        for r in csv.DictReader(stream,delimiter='\t'):
            if r['side']=='1':
                samples[r['cell']].append(int(r['cpu_ns'])/int(r['passes'])/int(r['units_per_pass']))
print('band active cells active_ns total_ns active_share')
for band in ['short','medium','short+medium','long','short+medium+long']:
    total=collections.Counter()
    for cell,costs in samples.items():
        prefix,case,api=cell.split('/')
        lang,length,size=case.split('-')
        if length not in band.split('+'):continue
        cost=statistics.median(costs)
        total['cells']+=1;total['cost']+=cost
        if active[lang+'-'+size] and (length=='short' or length=='medium' and api!='is_match'):
            total['active']+=1;total['share']+=cost
    print(band,total['active'],total['cells'],f"{total['share']:.1f}",f"{total['cost']:.1f}",f"{total['share']/total['cost']:.2%}")
