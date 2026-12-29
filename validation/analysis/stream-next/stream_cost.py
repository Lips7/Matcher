"""Conservative work model using prior full-walk acceptance counts and projected lengths."""
from collections import Counter, defaultdict
from pathlib import Path
from argparse import ArgumentParser
import csv
import re

here = Path(__file__).resolve().parent
q = ArgumentParser(description=__doc__)
q.add_argument('--scratch', type=Path, default=Path('/workspace/scratch'))
q.add_argument('--evidence', type=Path, default=here.parent / 'evidence')
q.add_argument('--repo', type=Path, default=here / 'trial')
q.add_argument('--balanced', action='store_true')
a = q.parse_args()
sets = dict(row.split('\t') for row in (a.evidence / 'active.tsv').read_text().splitlines())
subdirs = ['continuum/unstable/novel', 'horizon/scope-log/ordinary', 'flow/data', 'flow/confirm-log/work/data', 'horizon/hold/data']
m = a.repo / 'matcher_rs/process_map/NORMALIZE.txt'
norm = str.maketrans(dict(row.split('\t') for row in m.read_text().splitlines()))
with (a.evidence / 'columns.txt').open() as src:
    old = {(r['group'],r['width']): r for r in csv.DictReader(src, delimiter=' ') if r.get('fixtures') is not None}
sizes = defaultdict(Counter)
def split(n, history):
    stats = Counter(bytes=n, docs=1, prior=6*(n-5*(max(0,n-history)//6)))
    begin=0
    while begin<n:
        start=max(0,begin-history)
        capacity=4096-(begin-start)
        rem=n-begin
        take=rem if rem<=capacity else min(capacity,(rem+(history if a.balanced else 0))//2)
        assert take>0
        end=begin+take
        window=end-start
        assert window<=4096
        stride=max(0,window-history)//6
        width=window-5*stride
        stats.update(blocks=1,transitions=6*width,warmup=6*width-take,windows=window,
                     vector=take//16,tail=take%16,groups=(take+15)//16)
        begin=end
    return stats
for name,group in sorted(sets.items()):
    lang,width,kind=name.split('-',2)
    roots = [a.scratch/s/'external' for s in subdirs if (a.scratch/s/'external'/(name+'.docs')).is_file()]
    assert len(roots)==1
    root=roots[0]
    if group=='case':
        tags=['case',kind,'initial' if lang in ('de','en') else 'held']
    else:
        tags=['other','west' if kind=='mixed' else 'rules']
    terms=[]
    for row in (root/(name+'.rules')).read_text().splitlines():
        for key in re.split('[~&|]',row):
            key=key.replace(r'\b','').removesuffix('{2,}')
            terms.append(key.translate(norm).encode())
    history=max(map(len,terms))-1
    assert history<=63
    total=Counter()
    for raw in (root/(name+'.docs')).read_text().splitlines():
        total.update(split(len(raw.translate(norm).encode()),history))
    for tag in tags:
        sizes[tag,width].update(total)
        sizes[tag,'all'].update(total)
fields='docs bytes blocks oldTransitions transitions extra warmup vector tail groups accepted oldCmp mask11Cmp streamSSECompare mask11Decisions streamDecisions oldWrites streamWrites oldPayload streamPayload'.split()
print('set width',*fields)
for key,s in sorted(sizes.items()):
    if key not in old:continue
    base=old[key]
    assert s['bytes']==int(base['bytes']) and s['docs']==int(base['blocks'])
    count=int(base['accepted'])
    s['oldTransitions']=6*int(base['steps'])
    assert s['prior']==s['oldTransitions']
    s['extra']=s['transitions']-s['oldTransitions']
    s['accepted']=count
    s['oldCmp']=int(base['oldCmp'])
    s['mask11Cmp']=int(base['newCmp'])
    s['streamSSECompare']=4*s['vector']+s['tail']
    s['mask11Decisions']=int(base['newDecision'])
    s['streamDecisions']=s['groups']+count
    s['oldWrites']=8*count
    s['streamWrites']=4*s['transitions']
    # Payload only. Ignore both counter and pointer traffic and any state reload at the active output.
    s['oldPayload']=2*s['oldWrites']
    s['streamPayload']=s['streamWrites']+4*s['bytes']
    assert s['bytes']==16*s['vector']+s['tail']
    print(*key,*(s[k] for k in fields))
