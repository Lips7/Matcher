"""Summarize exclusive simulated costs, including all calls to the same symbol."""
from pathlib import Path
from collections import Counter, defaultdict
from statistics import mean,median
from csv import DictReader
import re,sys
def parse(path, expected):
    names={}
    costs=Counter()
    caller=None
    edge=False
    for line in path.read_text().splitlines():
        if line.startswith(('fn=','cfn=')):
            info,name=(line+' ').split(' ',1)
            i=info.partition('(')[2].partition(')')[0]
            if name: names[i]=name.strip()
            if line.startswith('fn='): caller=i
        if line.startswith('calls='):
            edge=True
        if line and line[0].isdigit():
            value=int(line.split()[-1])
            if not edge:costs[caller]+=value
            edge=False
    if costs.total()!=expected:
        raise RuntimeError((path,expected,costs.total()))
    out=Counter()
    for i,v in costs.items():
        name=names.get(i,"?")
        m=re.match(r'.*?matcher_rs::(search|query|views|matcher|compiler)::([^:<]+)',name)
        if 'scratch::Seen>' in name or 'scratch::Bitmap>' in name: group='membership'
        elif '::append_match_ids' in name or '::append_find_all' in name: group='outer'
        elif name.startswith('matcher_rs::query::literals::plain::visit_plain'): group='dispatch'
        elif m:group=m[1]+'.'+m[2]
        else:group='other'
        out[group]+=v
    return out

data=[]
for p in sorted(Path(sys.argv[1]).glob("*/ir.tsv")):
    for n,row in enumerate(DictReader(p.open(),delimiter='\t'),1):
        if row['query']=='build':continue
        total=int(row['Ir'])
        data.append((row,parse(p.parent/f'events.{n}',total)))
columns=sorted({s for r,c in data for s in c})
print("suite","case","query","Ir","units",*columns, sep='\t')
for row,cost in data:
    print(*(row[k] for k in ('suite','case','query','Ir','units')),*(cost[c] for c in columns),sep='\t')
for name in ['plain','short','varied','batch','matrix','single']:
    selected=[(r,c) for r,c in data if r['query'] in ('match_ids_into','find_all_into','batch_match_ids','batch_find_all') and {'plain':r['suite'].startswith('corpus'),'short':'short' in r['case'],'batch':r['query'].startswith('batch_'),'matrix':r['suite']=='matrix','varied':r['suite'].startswith('varied'),'single':not r['query'].startswith('batch_')}[name]]
    if not selected:continue
    score={k:mean(c[k]/int(r['Ir']) for r,c in selected) for k in columns}
    print(name,len(selected),' '.join(f'{k} {v:.1%}' for k,v in sorted(score.items(),key=lambda p:-p[1])[:10]),file=sys.stderr)
