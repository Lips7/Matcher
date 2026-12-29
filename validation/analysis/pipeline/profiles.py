"""Read existing Callgrind log self costs, removing startup via 30 minus 10 passes."""
from pathlib import Path
from collections import Counter, defaultdict
import re

here = Path(__file__).resolve().parent
logs = here.parents[1]/'eleventh/work'

def parse(path):
    names={}
    self=defaultdict(Counter)
    called=False
    for line in path.read_text().splitlines():
        if line.startswith('events:'):
            events=line.split()[1:]
        if line.startswith('totals:'):
            summary=Counter(dict(zip(events,map(int,line.split()[1:]))))
        m=re.match(r'^(c?fn)=\((\d+)\)(?: (.*))?$',line)
        if m:
            tag,num,name=m.groups()
            if name:names[num]=name
            if tag=='fn':current=num
            called=False
        elif line.startswith('calls='):called=True
        elif line and line[0] in '0123456789+-*':
            if not called:
                for event,val in zip(events,line.split()[1:]):
                    self[current][event]+=int(val)
            called=False
    out=defaultdict(Counter)
    for num,count in self.items():
        out[names[num]].update(count)
    assert sum(out.values(), Counter())==summary,(path,sum(out.values(), Counter()),summary)
    return out

def classify(name):
    if '::scan_lanes' in name: return 'lane_walk'
    if '::visit_ends' in name or '::occurrences' in name: return 'accept_evidence'
    if '::emit_positions' in name: return 'emit'
    if '::entry_or_default' in name or '::finish_positions' in name: return 'slots'
    if '::scan_folded' in name: return 'folded_dispatch'
    if '::original' in name: return 'offsets'
    if 'views::' in name: return 'projection'
    if '::ordered' in name or '::blocks' in name: return 'other_walk'
    if '::boundary' in name: return 'guards'
    return 'other'

events='Ir Dr Dw Bc Bcm'.split()
print('cell group',*events,'pct_Ir pct_Bcm')
for left in sorted(logs.glob('*-find_all_into-on-views11-10.data')):
    a=parse(left)
    b=parse(left.with_name(left.name.replace('-10.data','-30.data')))
    groups=defaultdict(Counter)
    for n in set(a)|set(b):
        b[n].subtract(a[n])
        groups[classify(n)].update(b[n])
        groups['all'].update(b[n])
    total=groups['all']
    for group,counts in sorted(groups.items()):
        print(left.name.split('-external-')[1].split('-find_all')[0],group,*(round(counts[key]/20,2) for key in events),*(f'{counts[e]/total[e]:.2%}' for e in ['Ir','Bcm']))
