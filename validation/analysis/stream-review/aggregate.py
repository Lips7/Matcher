"""Summarize simulated stream eligibility and sparse warm-up transitions by topology."""
from collections import Counter
from pathlib import Path
import csv
root=Path(__file__).resolve().parent
def read(stem):
    with (root/(stem+'.tsv')).open() as f:return {r['name']:Counter({k:int(v) for k,v in r.items() if k!='name' and k!='route'}) for r in csv.DictReader(f,delimiter='\t')}
a=read('adaptive')
c=read('collision')
r=read('routes')
def group(label,select):
    names=[n for n in a if select(n)]
    stats=sum((a[n] for n in names),Counter())
    old=sum((c[n] for n in names),Counter())
    assert stats['hits']==sum(r[n]['accept'] for n in names)
    print(f"{label:19} {len(names):3} {stats['rows']:4} {stats['own']:8} {stats['hits']:6} {stats['hits']/stats['own']:6.2%} {stats['probe']:5} {stats['prefix']:4} {stats['direct']:4} {stats['overflow']:3} {stats['dense']:8} {stats['dense']/stats['own']:6.2%} {stats['dense_hits']/stats['hits']:6.2%} {old['replay']/old['cols']:6.2%}")
print('Family              fix rows    bytes   ends  rate  probe pick dir over   dBytes dShare  dEnds replay')
for suffix in ['tail128','head128','head512']:
    group('EL/RU '+suffix,lambda n:n in ('el-long-'+suffix,'ru-long-'+suffix))
for n in ['el-long-tail2048','ko-long-head2048','ko-long-tail512','ko-long-tail2048','ko-medium-head2048','ko-medium-tail512','ko-medium-tail2048']:
    group(n,lambda name:name==n)
for suffix in ['localized','exceptions','choices','case24','case128','case512']:
    group('Long '+suffix,lambda n:n.endswith('-long-'+suffix))
group('Medium case',lambda n:'-medium-case' in n)
group('Long case',lambda n:'-long-case' in n)
group('Held control',lambda n:n.startswith('held-'))
