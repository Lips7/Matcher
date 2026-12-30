"""Frozen, post-measurement diagnostic. No invocation of a profile worker."""
import argparse,sys
from collections import Counter,defaultdict
from pathlib import Path
from report import rows,O
sys.path.insert(0,'/workspace/Matcher/scripts/perf')
import native_report as n

def run(matrix,variant):
    events={r['name']:r for r in rows('model.tsv')}
    assert len(events)==461
    masks={r['name']:int(r['masks']) for r in rows(O/'eleventh/structure/rows.tsv')}
    weights=defaultdict(dict)
    for r in rows(O/'twentysecond/paths/weights.tsv'):
        weights[r['panel']][r['cell']]=r
    subset=defaultdict(dict)
    for panel,planned in weights.items():
        schedule={}
        control=n.read(matrix/'runs'/f'{panel}-aa.tsv',plan=schedule)
        samples=n.read(matrix/'runs'/f'{panel}-{variant}.tsv',plan=schedule)
        assert control.keys()==samples.keys()
        noise=n.drift(control)
        signatures={cell:sig for cell,size,sig in schedule['schedule'][1] if not size}
        consumed=0
        for cell,pairs in samples.items():
            _,name,api=cell.split('/')
            batch=api.startswith('batch_')
            if panel.endswith('-eval') and batch:continue
            consumed+=1
            w=planned[cell]
            assert signatures[cell]==tuple(w[k] for k in ('cpu','units','proof'))
            m=events[name]
            assert m['docs']==w['units']
            n_docs=int(m['docs'])
            base=(n_docs,(n_docs*float(w['ns']),)*2)
            api=api.removeprefix('batch_').removesuffix('_into')
            width=name.split('-')[1]
            target='positions' if api in ('find','find_all') else 'witness' if api=='is_match' else 'ids'
            # Batch ID rows can reuse unmasked collectors. Only single calls are bypass proxies.
            proxy=('mask' if target=='ids' and not batch and masks[name]
                   else 'sparse' if 4*int(m['candidates'])<n_docs
                   else 'sharing' if int(m['fan']) else 'other')
            for kind in ['overall',api,f'{target}.{proxy}',f'{target}.{width}.{proxy}']:
                group=subset[batch,kind]
                assert cell not in group
                group[cell]=(pairs,base,n.direction(pairs,noise))
            if m['family'] in ('west','confirm','hold'):
                subset[batch,'mixed.'+api][cell]=(pairs,base,n.direction(pairs,noise))
        assert consumed==len(planned)
    print('mode stratum fixtures cells gCPU gWall fixed_CPU fixed_wall lower higher')
    assert all(len(subset[b,'overall'])==1548 for b in (False,True))
    for (batch,kind),group in sorted(subset.items()):
        data={k:v[0] for k,v in group.items()}
        weights={k:v[1] for k,v in group.items()}
        count=Counter(v[2] for v in group.values())
        fix,cells,cpu,wall,*_=n.summarize(data,(0,0))
        u,v,*_=n.cost_mix(data,weights,replay=False)
        print('batch' if batch else 'single',kind,fix,cells,*(f'{x:+.2%}' for x in (cpu,wall,u,v)),count[-1],count[1])
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--matrix',type=Path,default=O/'twentyfourth/matrix')
    p.add_argument('--variant',default='nominee24')
    a=p.parse_args()
    run(a.matrix,a.variant)
