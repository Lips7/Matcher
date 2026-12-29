"""Use only saved Callgrind profiles from 10 and 30 passes. No worker invocation."""
from collections import Counter, defaultdict
from pathlib import Path
import re
here=Path(__file__).resolve().parent
N=here.parent
work=N/'work'
workers=N.parents[1]/'batchlab'
cells=[c for p,c in (x.split('\t') for x in (work/'cases.tsv').read_text().splitlines()) if p=='natural-cjk']
sides=['ends10','views11']
events='Ir Dr Dw I1mr D1mr D1mw ILmr DLmr DLmw Bc Bcm Bi Bim'.split()
def profile(cell,side,count):
    stem='natural-cjk-'+cell.replace('/','-')+'-on-'+side+'-'+str(count)
    path=work/(stem+'.data')
    proof,=re.findall(r'^\d+ [0-9a-f]{16}$',path.with_suffix('.out').read_text(),re.M)
    lines=path.read_text().splitlines()
    assert ('cmd:  '+str(workers/('profile-on-'+side))+' '+cell.rsplit('/',1)[0]+' '+cell.rsplit('/',1)[1]+' --paired') in lines
    assert 'events: '+' '.join(events) in lines and 'positions: line' in lines
    calls=False
    obj=None
    names={}
    objs={}
    rows=defaultdict(Counter)
    summary=None
    for line in lines:
        if not line or line.startswith('#'):continue
        pair=re.match(r'^(c?)(fn|ob)=\((\d+)\)(?: (.+))?$',line)
        if pair:
            callee,kind,idx,value=pair.groups()
            labels=names if kind=='fn' else objs
            if value is not None:
                assert labels.setdefault(idx,value)==value
            if callee:
                if kind=='fn':target=labels[idx]
                continue
            if kind=='fn':fn=labels[idx]
            else:
                obj=Path(labels[idx]).name
                if obj=='profile-on-'+side:obj='worker'
            continue
        if line.startswith('calls='):
            assert not calls
            if target=='matcher_rs::views::mapping::changed_suffix':
                rows[obj,fn]['suffixCalls']+=int(line.split()[0][6:])
            calls=True
        elif line[0].isdigit() or line[0] in '*+-':
            if calls:
                calls=False
                continue
            vals=list(map(int,line.split()[1:]))
            assert len(vals)<=len(events)
            rows[obj,fn].update(dict(zip(events,vals)))
        elif line.startswith('totals:'): totals=list(map(int,line.split()[1:]))
        elif line.startswith('summary:'):summary=list(map(int,line.split()[1:]))
    assert totals==[sum(r[e] for r in rows.values()) for e in events]
    return rows,totals,summary,proof

def delta(cell,side):
    (a,ta,sa,pa),(b,tb,sb,pb)=[profile(cell,side,k) for k in (10,30)]
    assert pa==pb
    diff={k:{e:(b[k][e]-a[k][e])/20 for e in events+['suffixCalls']} for k in a.keys() | b.keys()}
    tot={e:(y-x)/20 for x,y,e in zip(ta,tb,events)}
    return diff,tot,pa,[y-x for x,y in zip(ta,sa)],[y-x for x,y in zip(tb,sb)]

