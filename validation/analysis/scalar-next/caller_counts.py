"""Self costs from saved Callgrind files. No collection or benchmarking."""
from pathlib import Path
import re
from collections import Counter
base=Path(__file__).resolve().parents[2]/'tenth/control-work'
def rows(f):
    lines=f.read_text().splitlines()
    names={}
    for s in lines:
        m=re.match(r'c?fn=\((\d+)\) (.+)',s)
        if m:names[m.group(1)]=m.group(2)
    events=next(s for s in lines if s.startswith('events:')).split()[1:]
    def counter(xs):return Counter(dict(zip(events,map(int,xs))))
    all_=counter(next(s for s in lines if s.startswith('summary:')).split()[1:])
    active=child=False
    self_cost=Counter()
    alias=Counter()
    for s in lines:
        if s.startswith('fn='):
            m=re.match(r'fn=\((\d+)\)',s)
            name=names.get(m.group(1),'') if m else s[3:]
            active='::xor::Rows>::walk::' in name
            projected='::walk::<true,' in name
        elif s.startswith('calls='):child=True
        elif re.match('^[0-9+*-]',s):
            if active and not child:
                ticks=counter(s.split()[1:])
                self_cost.update(ticks)
                if projected:alias.update(ticks)
            child=False
    return all_,self_cost,alias
keys=['Ir','Dr','D1mr','Bc','Bcm']
print('cell worker allIr rowsIr rowsShare aliasShare readShare D1missShare conditionalShare predictedMissShare')
for line in (base/'cases.tsv').read_text().splitlines():
    panel,cell=line.split('\t')
    stem=panel+'-'+cell.replace('/','-')
    for side in ('joint9','ends10'):
        short,long=[rows(base/f'{stem}-on-{side}-{n}.data') for n in (10,30)]
        total,own,alias=[Counter({k:(l[k]-s[k])/20 for k in keys}) for s,l in zip(short,long)]
        print(cell,side,round(total['Ir']),round(own['Ir']),f"{own['Ir']/total['Ir']:.1%}",f"{alias['Ir']/max(1,own['Ir']):.1%}",*(f'{own[k]/total[k]:.1%}' for k in keys[1:]))
