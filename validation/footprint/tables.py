"""Link individual paired costs and exact document traces. No timers in this script."""
import csv,gzip
from collections import defaultdict,Counter
from pathlib import Path
from statistics import mean
here=Path(__file__).resolve().parent/'results'
def table(path):
    with (here/path).open() as f:
        return {r['cell']:r for r in csv.DictReader(f,delimiter='\t')}
def hits(stem):
    counts=defaultdict(list)
    with gzip.open(here/f'{stem}.tsv.gz','rt') as f:
        for r in csv.DictReader(f,delimiter='\t'):
            if r['api']=='is_match' and int(r['walk']):
                counts['external/'+r['case']+'/find_all_into'].append(int(r['bytes']) if int(r['results']) else 10**9)
    return counts
with (here/'bypass.tsv').open('w') as f:
    out=csv.writer(f,delimiter='\t',lineterminator='\n')
    out.writerow('panel cell docs full lanes scalar_steps accepts hits outputs accepts_per_kB first_hit_within_32B_pct first_hit_within_64B_pct reports table_bytes full_table CPU_pct wall_pct direction'.split())
    for key,v in [('refull','dense'),('perturb','perturb')]:
        ref=table(v+'.txt');new=table(v+'-nf.txt');lens=hits(v)
        for k,t in table(key+'-nf.tsv').items():
            d=ref[k];a=new[k]
            assert d['results']==a['results']
            out.writerow([key,k,d['docs'],d['full'],d['lanes'],a['steps'],a['accept'],a['hits'],a['results'],round(1000*float(a['accept_per_bytes']),2),*(round(100*mean(x<=n for x in lens[k]),1) if lens[k] else '' for n in (32,64)),d['reports'],d['table_bytes'],d['full_table'],t['cpu_pct'],t['wall_pct'],t['direction']])
with (here/'dispatch.tsv').open('w') as f:
    groups=defaultdict(lambda:Counter())
    for k,d in table('dense.txt').items():
        a=k.split('/')[2]
        group=groups[a,d['index']]
        group['cells']+=1
        for x in ('docs','walk','full','lanes','byte_dfa'):group[x]+=int(d[x])
    w=csv.writer(f,delimiter='\t',lineterminator='\n')
    w.writerow('api plan cells docs walk full lanes byte_dfa'.split())
    for k,d in sorted(groups.items()):w.writerow([*k,*d.values()])
with (here/'footprints.tsv').open('w') as f:
    keys='index table_bytes steps bytes accept hits zero fail loads rows offsets lines pages total_rows total_offsets total_lines total_pages lru_miss_per_steps zero_miss_per_lru_miss'.split()
    w=csv.writer(f,delimiter='\t',lineterminator='\n')
    w.writerow(['cell','mode']+keys)
    for v in ['sparse','dense','short','stripe']:
        for k,d in table(v+'.txt').items():
            if k.startswith(('external/ru-','external/el-','external/hi-')) and int(d['walk']): w.writerow([k,v]+[d[x] for x in keys])
