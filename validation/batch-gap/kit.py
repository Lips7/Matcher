"""Verify, execute or summarize the frozen same-binary batch plan."""
import argparse, csv, hashlib, json, math, os, statistics as stats, subprocess, sys, tempfile
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from plan import HERE, SCRATCH, PERF, WORKER, read_plan, selectors, sha, table

sys.path.insert(0,str(PERF))
import native_pair, native_report as report
if not __debug__:
    raise RuntimeError('Validation requires Python assertions enabled')


def check():
    for name in ('SHA256SUMS','inputs.sha256'):
        subprocess.run(['sha256sum','-c','--quiet',name], cwd=HERE,check=True)
    cells=[]
    for r in read_plan():
        assert 0<int(r['size'])<=int(r['docs'])
        for mode,api,aa,ab in selectors(r):
            aa1,aa2=native_pair.queries(aa.rsplit('/',1)[1])
            ab1,ab2=native_pair.queries(ab.rsplit('/',1)[1])
            assert aa1==aa2==ab1 and ab1!=ab2
            cells.append(dict(fixture=r['fixture'],mode=mode,api=api,control=aa,comparison=ab))
    assert len(cells)==240 and (HERE/'cells.tsv').read_text()==table(cells)

def load(path,r,cfg,cpu):
    """Independently require the planned ABBA schedule and original fixture identity."""
    cells={k for _,_,aa,ab in selectors(r) for k in (aa,ab)}
    count=Counter()
    passes={}
    with path.open() as f:
        for x in csv.DictReader(f, delimiter='\t'):
            cell=x['cell']
            assert cell in cells and x['proof']==r['proof'] and x['units_per_pass']==r['docs'],(path,x)
            assert int(x['cpu'])==cpu
            block,slot=divmod(count[cell],4)
            pair=block//cfg['blocks']
            order=('0110','1001')[(block%cfg['blocks']+pair)%2]
            assert (int(x['pair']),int(x['block']),int(x['slot']),x['side'])==(pair,block,slot,order[slot])
            assert passes.setdefault((cell,pair),x['passes'])==x['passes']
            count[cell]+=1
    assert count==Counter({c:4*cfg['pairs']*cfg['blocks'] for c in cells}),path
    bases={}; clocks={}
    samples=report.read(path,baselines=bases,clocks=clocks)
    return samples,bases,clocks

def config(args,plan):
    order=sorted(plan,key=lambda r:hashlib.sha256((r['rules_sha256']+r['width']).encode()).digest())
    cpus=[int(i) for i in args.cpus.split(',')]
    assert len(set(cpus))==len(cpus) and set(cpus)<=os.sched_getaffinity(0)
    assert args.pairs>=2 and args.blocks>=2 and args.blocks%2==0 and args.ms>=1
    return dict(plan=sha(HERE/'plan.tsv'),cells=sha(HERE/'cells.tsv'),worker=sha(WORKER),
                pairs=args.pairs,blocks=args.blocks,ms=args.ms,
                cpu={r['fixture']:cpus[i%len(cpus)] for i,r in enumerate(order)})

def run(out,args):
    check()
    plan=read_plan()
    cfg=config(args,plan)
    out.mkdir(exist_ok=True)
    meta=out/'config.json'
    if meta.exists():
        assert json.loads(meta.read_text())==cfg, 'Use the original parameters to resume or choose another output directory.'
    else:
        with meta.open('x') as f:json.dump(cfg,f,indent=2)
    jobs=defaultdict(list)
    for i,r in enumerate(plan):
        jobs[cfg['cpu'][r['fixture']]].append((i,r))
    def execute(cpu):
        for i,r in jobs[cpu]:
            name=r['fixture']; dest=out/(name+'.tsv')
            if dest.exists():
                load(dest,r,cfg,cpu)
                continue
            # Adjacent controls and comparisons. Flip which launches first across fixtures/APIs.
            cells=[]
            for j,(_,_,aa,ab) in enumerate(selectors(r)):
                cells.extend((aa,ab) if (i+j)%2==0 else (ab,aa))
            with tempfile.TemporaryDirectory(prefix='pending-',dir=out) as work:
                path=Path(work)/'blocks.tsv'
                cmd=[sys.executable,'-B',str(PERF/'native_pair.py'),str(WORKER),str(WORKER),
                     str(path),'--cpu',str(cpu),'--pairs',str(cfg['pairs']),'--blocks',str(cfg['blocks']),
                     '--ms',str(cfg['ms']),*cells]
                env={**os.environ,'MATCHER_BENCH_DATA':str(SCRATCH/r['data']),'PYTHONDONTWRITEBYTECODE':'1'}
                env.pop('MATCHER_EXTERNAL_REPORT',None)
                subprocess.run(cmd,cwd=HERE,env=env,stdout=subprocess.DEVNULL,check=True)
                load(path,r,cfg,cpu)
                os.link(path,dest)
                print(cpu,name,'verified',flush=True)
    with ThreadPoolExecutor(max_workers=len(jobs)) as pool:
        list(pool.map(execute,jobs))
    check()

def validate_config(cfg):
    assert cfg['plan']==sha(HERE/'plan.tsv') and cfg['cells']==sha(HERE/'cells.tsv')
    assert cfg['worker']==next(s.split()[0] for s in (HERE/'inputs.sha256').read_text().splitlines() if s.endswith(str(WORKER)))
    assert cfg['pairs']>=2 and cfg['blocks']>=2 and cfg['blocks']%2==0 and cfg['ms']>=1
    assert set(cfg['cpu'])=={r['fixture'] for r in read_plan()}

def analyze(out):
    cfg=json.loads((out/'config.json').read_text())
    validate_config(cfg)
    rows=[]; controls=defaultdict(dict)
    for r in read_plan():
        name=r['fixture']; cpu=cfg['cpu'][name]
        pairs,base,clocks=load(out/(name+'.tsv'),r,cfg,cpu)
        for mode,api,aa,ab in selectors(r):
            controls[mode][aa]=pairs[aa]
            units,ns=base[ab]
            rows.append(dict(fixture=name,width=r['width'],family=r['family'],mode=mode,
                             api=api,cpu=cpu,docs=units,size=int(r['size']),tail=int(r['tail']),
                             possible_chunks=int(r['possible_chunks']),aa=pairs[aa],ab=pairs[ab],
                             clock=clocks[ab],base=[x/units for x in ns]))
    noise={mode:report.drift(c) for mode,c in controls.items()}
    detail=[]; groups=defaultdict(list)
    for row in rows:
        mode,api,width=row['mode'],row['api'],row['width']
        outrow={k:v for k,v in row.items() if k not in ('aa','ab','base','clock')}
        row['flag']=outrow['flag']=report.direction(row['ab'],noise[mode])
        row['delta']=[]
        for i,clock in enumerate(('cpu','wall')):
            a=stats.median(x[i] for x in row['aa'])
            b=stats.median(x[i] for x in row['ab'])
            row['delta'].append(math.expm1(b))
            outrow[clock+'_aa_pct']=100*math.expm1(a)
            outrow[clock+'_pct']=100*math.expm1(b)
            outrow[clock+'_baseline_ns_doc']=row['base'][i]
            outrow[clock+'_paired_candidate_ns_doc']=row['base'][i]*math.exp(b)
        for i,k in enumerate(('base_wall_cpu','candidate_wall_cpu','relative_wall_cpu')):
            outrow[k]=math.exp(stats.median(x[i] for x in row['clock']))
        detail.append(outrow)
        for subset in ('all',width,*(['primary','primary-'+row['family']] if width!='long' else [])):
            groups[mode,subset,'all'].append(row)
            groups[mode,subset,api].append(row)
    result=[]
    for (mode,subset,api),items in sorted(groups.items()):
        n=len(items)
        rec=dict(mode=mode,subset=subset,api=api,cells=n,
                 fixtures=len({x['fixture'] for x in items}),
                 reductions=sum(x['flag']==-1 for x in items),
                 increases=sum(x['flag']==1 for x in items))
        for i,clock in enumerate(('cpu','wall')):
            def metric(key,value):rec[clock+'_'+key]=round(value,5)
            metric('aa_p90_pct',100*math.expm1(noise[mode][i]))
            metric('aa_median_pct',100*math.expm1(stats.median(stats.median(p[i] for p in r['aa']) for r in items)))
            metric('median_pct',100*math.expm1(stats.median(stats.median(p[i] for p in r['ab']) for r in items)))
            for label,replay in [('unit',False),('docs',True)]:
                weights=[r['docs'] if replay else 1 for r in items]
                a=[r['base'][i]*k for r,k in zip(items,weights)]
                d=[t*r['delta'][i] for t,r in zip(a,items)]
                denom=sum(a); work=sum(weights)
                metric(label+'_base_ns_doc',denom/work)
                metric(label+'_candidate_ns_doc',(denom+sum(d))/work)
                metric(label+'_pct',100*sum(d)/denom)
                # Positive screened savings vs incumbent owned batch.
                sign=1 if mode=='owned' else -1
                burden=denom+sum(d) if mode=='owned' else denom
                metric(label+'_screened_pct',100*sum(sign*x for x,r in zip(d,items) if r['flag']==sign)/burden)
        result.append(rec)
    assert len(detail)==240
    for name,data in [('details',detail),('summary',result)]:
        (out/(name+'.tsv')).write_text(table(data))
    print('mode subset api cells median_CPU% unit_CPU% docs_CPU% median_wall% unit_wall% docs_wall% lower higher')
    for r in result:
        if r['subset'] in ('primary','short','medium','long') and (r['api']=='all' or r['subset']=='primary'):
            print(r['mode'],r['subset'],r['api'],r['cells'],*(f'{r[c+"_"+m+"_pct"]:+.2f}' for c in ('cpu','wall') for m in ('median','unit','docs')),r['reductions'],r['increases'])

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('command',choices=('check','run','report'))
    p.add_argument('--out',default='runs')
    p.add_argument('--cpus',default='2')
    p.add_argument('--pairs',type=int,default=2)
    p.add_argument('--blocks',type=int,default=4)
    p.add_argument('--ms',type=int,default=3)
    args=p.parse_args()
    out=(HERE/args.out).resolve()
    assert out.parent==HERE
    if args.command=='check':
        check();print('READY',len(read_plan()),'fixtures, 240 comparisons + 240 matched A/A')
    elif args.command=='run':
        run(out,args)
        analyze(out)
    else:
        analyze(out)
