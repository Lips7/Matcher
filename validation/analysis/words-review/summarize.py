from pathlib import Path
from statistics import median
import csv
with Path(__file__).with_name('memory.tsv').open() as f:
    data=[r for r in csv.DictReader(f,delimiter='\t') if r['group']!='ids']
assert len(data)==116
rows=[]
for v,n in zip(data[::2],data[1::2]):
    assert v['name']==n['name']
    assert v['mode']=='variant' and n['mode']=='ordinary'
    a,b=int(v['net_bytes']),int(n['net_bytes'])
    rows.append((v['group'],v['name'],int(v['added']),a,b,b/a-1))
print('panel\tadded\tcount\tpositive\tvariant_net\tordinary_net\ttotal_delta\tmin\tmedian\tmax')
for panel in ['scope','hold','both']:
    for added in [0,1,None]:
        sample=[row for row in rows if (row[0]==panel or panel=='both') and (added==None or row[2]==added)]
        if not sample:continue
        a,b=[sum(row[i] for row in sample) for i in [3,4]]
        delta=[row[5] for row in sample]
        print(panel,added if added is not None else 'all',len(sample),sum(1 for d in delta if d>0),a,b,*(format(d,'.1%')for d in [b/a-1,min(delta),median(delta),max(delta)]),sep='\t')
print('largest_delta',max(rows,key=lambda r:r[5]))
print('nonpositive',[r[1] for r in rows if r[5]<=0])
