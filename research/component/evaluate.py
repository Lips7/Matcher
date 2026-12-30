"""Optional read-only report on predeclared native-pair tables, with frozen R22 weights."""
import argparse,csv,sys
from collections import Counter,defaultdict
from pathlib import Path
import native_report as nr
here=Path(__file__).resolve().parent
def rows(p):
    with p.open() as file:yield from csv.DictReader(file,delimiter='\t')
def evaluate(matrix,variant,weights_path):
    cohorts={r['name']:r for r in rows(here/'strata.tsv')}
    assert len(cohorts)==461
    selected=defaultdict(dict)
    for r in rows(weights_path):
        if not r['cell'].endswith('/is_match') and not r['cell'].endswith('/batch_is_match'):continue
        selected[r['panel']][r['cell']]=r
    sets=defaultdict(dict)
    for panel,target in sorted(selected.items()):
        plan={}
        controls=nr.read(matrix/'runs'/f'{panel}-aa.tsv',plan=plan)
        samples=nr.read(matrix/'runs'/f'{panel}-{variant}.tsv',plan=plan)
        assert samples.keys()==controls.keys()
        sig={k:s for k,n,s in plan['schedule'][1] if not n}
        noise=nr.drift(controls)
        for cell,r in target.items():
            assert tuple(r[k] for k in ('cpu','units','proof'))==sig[cell]
            _,name,api=cell.split('/')
            stratum=cohorts[name]
            assert stratum['docs']==r['units']
            n=int(r['units'])
            weight=(n,(n*float(r['ns']),)*2)
            width,kind=stratum['width'],stratum['class']
            exposure='active' if int(stratum['active_docs']) else 'inactive'
            for name in ['all',exposure,width,kind,width+'-'+kind,width+'-'+exposure,'family-'+stratum['family']]:
                assert cell not in sets[api,name]
                sets[api,name][cell]=(samples[cell],weight,nr.direction(samples[cell],noise))
    for api in ('is_match','batch_is_match'):
        assert len(sets[api,'all'])==387
        assert len(sets[api,'active'])==253
    print('api stratum cells eqCPU eqWall fixedCPU fixedWall lower higher')
    for (api,key),group in sorted(sets.items()):
        results={k:v[0] for k,v in group.items()}
        weights={k:v[1] for k,v in group.items()}
        directions=Counter(v[2] for v in group.values())
        _,n,c,w,*_=nr.summarize(results,(0,0))
        u,v,*_=nr.cost_mix(results,weights,replay=False)
        print(api,key,n,*(f'{t:+.2%}' for t in (c,w,u,v)),directions[-1],directions[1])
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--matrix',type=Path,default=here.parent/'component')
    p.add_argument('--variant',default='component25')
    p.add_argument('--weights',type=Path,default=here.parents[1]/'twentysecond/paths/weights.tsv')
    args=p.parse_args()
    evaluate(args.matrix,args.variant,args.weights)
