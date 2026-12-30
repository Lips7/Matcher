"""Split stable normalized scan by eligible complete contracts and controls."""
from pathlib import Path
import sys
root=Path(__file__).resolve().parent
panel=Path(sys.argv[1]) if len(sys.argv)>1 else root/'translation'
sys.path.insert(0,str(panel))
from summary import report
def scope(k):
    _,key,api=k.split('/')
    lang,length,rule=key.split('-')
    stable=lang in {'ar','he','hi'}
    active=length=='long' and stable and not api.endswith('is_match')
    return active,stable,lang,length,rule
p='natural-other natural-other-batch'
for v in sorted({r.split()[2] for r in (panel/'results/labels').read_text().splitlines()}-{'aa'}):
    print(v)
    for label,f in [
        ('activated',lambda a,s,g,l,r:a),('unchanged',lambda a,s,g,l,r:not a),
        ('long alternative',lambda a,s,g,l,r:l=='long' and not s),
        ('witness',lambda a,s,g,l,r:l=='long' and s and not a),
        ('stable S/M',lambda a,s,g,l,r:l!='long' and s),
        *[(lang,lambda a,s,g,l,r,x=lang:a and g==x) for lang in ('ar','he','hi')],
        *[(kind,lambda a,s,g,l,r,x=kind:a and r.startswith(x)) for kind in ('tail','head')]]:
        report(label,p,v,select=lambda k:f(*scope(k)))
