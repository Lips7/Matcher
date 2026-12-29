"""Post-hoc family deletion sensitivity, without counting overlapping panels twice."""
from pathlib import Path
from collections import defaultdict
import sys
import native_report as n
root=Path(__file__).resolve().parent
names=['natural-other','natural-cjk','natural-other-batch','natural-cjk-batch',
       'fresh-eval','confirm-eval','hold-eval','rules-eval','language-s','language-b',
       'novel-s','novel-b','novel-hold-s','novel-hold-b']
def collect(kind):
    directory={'views11':'probe','stream11':'wider'}[kind]
    base='on-ends10'
    groups=[('exposure' if p.endswith('-eval') and p!='rules-eval' else directory,p) for p in names]
    groups+=[('exposure',p+'-batch') for p in ['fresh','confirm','hold','rules']]
    modes=[{},{}]
    family={}
    for directory,panel in groups:
        path=root/directory
        specs=[row.split() for row in (path/'results/labels').read_text().splitlines() if row.split()[1]==panel and row.split()[2] in ('aa',kind)]
        assert sorted(x[3:5] for x in specs)==sorted([[base,base],[base,'on-'+kind]])
        schedule={}
        aa=n.read(path/'runs'/f'{panel}-aa.tsv',plan=schedule)
        clocks={}
        sample=n.read(path/'runs'/f'{panel}-{kind}.tsv',plan=schedule,baselines=clocks)
        assert aa.keys()==sample.keys()
        noise=n.drift(aa)
        for k,pairs in sample.items():
            fixture,api=k.rsplit('/',1)
            is_batch=api.startswith('batch_')
            if is_batch and panel.endswith('-eval'):continue
            key=fixture+'/'+api.removeprefix('batch_').removesuffix('_into')
            assert key not in modes[is_batch], (directory,panel,key)
            cohort=panel.partition('-')[0]
            if cohort in {'fresh','confirm','hold'}:cohort='western'
            assert family.setdefault(key,cohort)==cohort
            modes[is_batch][key]=pairs,clocks[k],n.direction(pairs,noise)
    assert modes[0].keys()==modes[1].keys() and len(modes[0])==1548
    for key in modes[0]:
        assert modes[0][key][1][0]==modes[1][key][1][0],key
    print('base',base,kind,'mode stratum fixtures calls CPU wall unitCPU unitWall passCPU passWall repeatable_lower repeatable_higher')
    for batch,rows in enumerate(modes):
        def report(label,f):
            stats={k:x for k,x in rows.items() if f(k)}
            data={k:x[0] for k,x in stats.items()}
            clocks={k:x[1] for k,x in stats.items()}
            fix,calls,c,w,*_=n.summarize(data,(0,0))
            u,v,*_=n.cost_mix(data,clocks,replay=False)
            r,s,*_=n.cost_mix(data,clocks,replay=True)
            print('batch' if batch else 'single',label,fix,calls,*(f'{a:+.2%}' for a in [c,w,u,v,r,s]),*(sum(y[2]==d for y in stats.values()) for d in [-1,1]))
        report('overall',lambda k:True)
        for width in ['short','medium','long']:report(width,lambda k:f'-{width}-' in k)
        for api in ['is_match','find','match_ids','find_all']:report(api,lambda k:k.endswith('/'+api))
        assert set(family.values())=={'western','language','natural','rules','novel'}
        for group in sorted(set(family.values())):
            report(group,lambda k:family[k]==group)
            report('omit-'+group,lambda k:family[k]!=group)
        # A case panel and a western panel may share the source language.
        # Keep the version without either family visible as a control.
        report('other',lambda k:family[k] not in ('western','novel'))
        report('no-de',lambda k:not k.startswith('external/de-'))
        report('no-western-or-de',lambda k:family[k]!='western' and not k.startswith('external/de-'))
    return modes[0].keys()
if __name__=='__main__':
    modes=[collect(k) for k in (sys.argv[1:] or ['views11','stream11'])]
    assert all(m==modes[0] for m in modes)
