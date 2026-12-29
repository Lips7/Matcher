"""Read-only independent ABBA replay. Usage: python3 -B recheck.py [ROOT12 ROOT14 ROOT16]."""
import csv,math,sys
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
from statistics import median,mean
from types import SimpleNamespace as Row

here=Path(__file__).resolve().parent
if len(sys.argv)==4:
    t,f,s=map(Path,sys.argv[1:])
else:
    o=here.parents[1]
    t,f,s=o/'twelfth/package/validation',o/'fourteenth/package/validation',o/'sixteenth'
inputs={}
def digest(p):return sha256(p.read_bytes()).hexdigest()
def table(path):
    with path.open() as stream:
        yield from csv.DictReader(stream,delimiter='\t')
def write(name,rows):
    with (here/name).open('w') as f:
        w=csv.DictWriter(f,fieldnames=rows[0],delimiter='\t',lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
def pct(x):return round(100*math.expm1(x),4)
def p90(seq):
    seq=sorted(abs(x) for x in seq)
    return seq[math.ceil(len(seq)*.9)-1]
def stamp(path,label):
    h=digest(path)
    assert inputs.setdefault(label,h)==h
    return h
def readpanel(folder,panel,base,variant,count,expected):
    """Check both TSVs against plan and worker names. Ratios keep the process pair as replicate."""
    plan=folder/'plans'/(panel+'.txt')
    ph=stamp(plan,folder.name+'/plans/'+plan.name)
    keys=set(plan.read_text().splitlines())
    assert len(keys)==len(plan.read_text().splitlines())
    layout={}
    def sample(which):
        path=folder/'runs'/(panel+'-'+which+'.tsv')
        stamp(path,folder.name+'/runs/'+path.name)
        files=path.with_suffix('.digests').read_text().splitlines()
        assert len(files)==3 and files[2].split()[0]==ph
        for meta,v in zip(files,[base,base if which=='aa' else which]):
            h,p=meta.split()
            assert p.endswith('profile-on-'+v) and inputs.setdefault('profile-on-'+v,h)==h
        blocks=defaultdict(list)
        signatures={}
        for r in table(path):
            key=r['cell']
            ident=(r['units_per_pass'],r['proof'],r['cpu'])
            assert key in keys and signatures.setdefault(key,ident)==ident
            if expected:
                assert ident[:2]==expected[key]
            blocks[key,int(r['pair']),int(r['block'])].append(r)
        assert signatures.keys()==keys and len({v[2] for v in signatures.values()})==1
        grouped=defaultdict(list)
        workers=defaultdict(list)
        for (k,i,b),rows in blocks.items():
            order=''.join(r['side'] for r in rows)
            assert order in ('0110','1001') and [int(r['slot']) for r in rows]==list(range(4))
            assert 0<=b<4*count and i==b//4 and layout.setdefault((i,b),order)==order
            p=int(rows[0]['passes'])
            assert p>0 and all(int(r['passes'])==p for r in rows)
            for r in rows:
                workers[k,i,r['side']].append(int(r['cpu_ns'])/p)
            ratios=[]
            for clock in ['cpu_ns','wall_ns']:
                sides=[sum(int(r[clock]) for r in rows if r['side']==x) for x in '01']
                ratios.append(math.log(sides[1]/sides[0]))
            grouped[k,i].append(ratios)
        cells={}
        for k in keys:
            pairs=[]
            weights=[]
            for i in range(count):
                g=grouped[k,i]
                assert len(g)==4
                pairs.append(tuple(map(median,zip(*g))))
                weights.extend(median(workers[k,i,side]) for side in '01')
            cells[k]=(pairs,median(weights)/int(signatures[k][0]))
        assert len(grouped)==len(keys)*count and len(layout)==4*count
        return cells,signatures
    aa,sign=sample('aa')
    ab,sign2=sample(variant)
    assert sign==sign2
    noise=tuple(p90(median(x[j] for x in a[0]) for a in aa.values()) for j in (0,1))
    return {k:(ab[k][0],aa[k][0],aa[k][1],noise,sign[k]) for k in keys}
fixed={r['cell']:r for r in table(t/'costs/weights.tsv')}
paths={r['name']:int(r['eligible'])>0 for r in table(t/'analysis/early/coverage.tsv')}
prose={r['name']:r for r in table(here/'inputs.tsv')}
opportunities={r['name']:r for r in table(here/'opportunities.tsv')}
assert len(fixed)==3096 and len(prose)==60 and len(opportunities)==108
stamp(here/'opportunities.tsv','opportunities')
stamp(here/'software.tsv','software')
software={r['name']:r for r in table(here/'software.tsv')}
for label,p in [('weights',t/'costs/weights.tsv'),('coverage',t/'analysis/early/coverage.tsv'),('prose',here/'inputs.tsv')]:
    stamp(p,label)
main=sorted({r['panel'] for r in fixed.values()})
allpanels=sorted(p.stem for p in (t/'reverse/plans').glob('*.txt'))
entries=[]
def add(run,folder,base,variant,panels,pairs):
    expected=None
    if run in ('cross','holdout'):
        expected={r['cell']:(r['units_per_pass'],r['proof']) for r in table(folder/'expected.tsv')}
        stamp(folder/'expected.tsv',run+'/expected.tsv')
    for panel in panels:
        D=readpanel(folder,panel,base,variant,pairs,expected)
        for k,(ab,aa,ns,noise,sign) in sorted(D.items()):
            _,name,api=k.split('/')
            mode='B' if api.startswith('batch_') else 'S'
            witness=api in ('is_match','batch_is_match')
            if mode=='B' and panel.endswith('-eval'):continue
            if run!='direct' and not witness:continue
            if panel in main:
                family='main'
                w=fixed[k]
                assert (w['units'],w['proof'],w['cpu'],w['panel'])==(*sign,panel)
                ns=float(w['ns'])
            elif run in ('cross','holdout'):
                family=run
            else:family=panel.split('-')[0]
            length=next((u for u in ('short','medium','long') if '-'+u+'-' in name),'other')
            lang=name.split('-')[0]
            if panel.startswith(('books-','vocab-','held-')):lang=panel.split('-')[1]
            if family in ('cross','holdout'):
                lang=panel.split('-')[1]
                eligible=bool(int(prose[name]['eligible']))
            elif family=='main':eligible=paths.get(name,False)
            else:eligible=None
            invert=variant=='views11'
            mult=-1 if invert else 1
            test=base if invert else variant
            ref=variant if invert else base
            cpu=[mult*x for x,y in ab]
            wall=[mult*y for x,y in ab]
            ct,wt=noise
            def above(sign,dual=False):
                return all(sign*c>ct and (not dual or sign*w>wt) for c,w in zip(cpu,wall))
            entries.append(Row(run=run,compare=test+'/'+ref,panel=panel,cell=k,mode=mode,lang=lang,
                name=name,api=api,witness=witness,family=family,length=length,on=eligible,
                cpu=median(cpu),wall=median(wall),aa=median(x for x,y in aa),ct=ct,wt=wt,
                cpus=cpu,weight=ns,proof=sign[1],units=int(sign[0]),down=above(-1),up=above(1),
                both_down=above(-1,True),both_up=above(1,True)))
add('direct',t/'contracts','views11','source12',allpanels,2)
add('reverse',t/'reverse','source12','views11',allpanels,3)
for v in ('cert14','direct14'):
    add('options',f/'witnesses','source12',v,allpanels,3)
add('holdout',f/'holdout','views11','source12',['more-'+p for p in ('de','fr','es')],3)
for v in ('views11','cert14','direct14'):
    add('cross',s/'crossrun','source12',v,['cross-'+p for p in ('de','fr','es')],3)

summary=[]
def avg(g,x):return pct(mean(getattr(e,x) for e in g))
def fixed_pct(g):
    return round(100*sum(e.weight*math.expm1(e.cpu) for e in g)/sum(e.weight for e in g),4)
def groups(tag,g):
    if not g:return
    e=g[0]
    lo=[fixed_pct([r for r in g if r.lang!=key]) for key in sorted({r.lang for r in g}) if any(r.lang!=key for r in g)]
    summary.append(dict(run=e.run,compare=e.compare,mode=e.mode,family=e.family,group=tag,n=len(g),
        gCPU=avg(g,'cpu'),gWall=avg(g,'wall'),fixedCPU=fixed_pct(g),omit_min=min(lo,default=''),omit_max=max(lo,default=''),
        gAA=avg(g,'aa'),slower=sum(r.cpu>0 for r in g),cpu_lower=sum(r.down for r in g),cpu_higher=sum(r.up for r in g),
        dual_lower=sum(r.both_down for r in g),dual_higher=sum(r.both_up for r in g)))
chunks=defaultdict(list)
for e in entries:chunks[e.run,e.compare,e.mode,e.family].append(e)
for (run,test,mode,fam),cells in sorted(chunks.items()):
    W=[e for e in cells if e.witness]
    groups('all',W)
    if fam=='held':
        for panel in sorted({e.panel for e in W}):
            R=[e for e in W if e.panel==panel]
            groups(panel+'.mixed',[e for e in R if not e.name.endswith('-raw64')])
            groups(panel+'.raw',[e for e in R if e.name.endswith('-raw64')])
            assert all(int(software[e.name]['docs'])==e.units for e in R if e.name in software)
    if fam in ('books','vocab'):
        for p in ('de','es','fr'):
            groups(p+'.short',[e for e in W if e.lang==p and e.length=='short'])
    if fam=='main':
        assert len(W)==387
        if run=='direct':
            assert len(cells)==1548
            groups('all_apis',cells)
            groups('other_apis',[e for e in cells if not e.witness])
            for api in sorted({e.api for e in cells}):
                groups(api,[e for e in cells if e.api==api])
        groups('omit_case',[e for e in W if not e.panel.startswith('novel')])
        groups('on',[e for e in W if e.on])
        groups('de-medium-localized',[e for e in W if e.name=='de-medium-localized'])
        assert {e.name for e in W if e.on}==opportunities.keys()
        assert all(e.units==int(opportunities[e.name]['docs']) for e in W if e.on)
        for size in ('all','short','medium'):
            for testname,positive in [('excess',True),('other',False)]:
                R=[e for e in W if e.on and (e.length==size or size=='all')
                   and (int(opportunities[e.name]['extraBytes'])>0)==positive]
                groups(size+'.'+testname,R)
                groups(size+'.'+testname+'.omit_de',[e for e in R if e.lang!='de'])
                groups(size+'.'+testname+'.omit_case',[e for e in R if not e.panel.startswith('novel')])
        groups('off',[e for e in W if not e.on])
    for size in ('short','medium','long'):
        G=[e for e in W if e.length==size]
        groups(size,G)
        if fam in ('main','cross','holdout'):
            groups(size+'.on',[e for e in G if e.on])
            groups(size+'.off',[e for e in G if not e.on])
        if fam=='main':
            groups(size+'.on_case',[e for e in G if e.on and e.panel.startswith('novel')])
            groups(size+'.on_other',[e for e in G if e.on and not e.panel.startswith('novel')])
            groups(size+'.natural',[e for e in G if e.panel.startswith('natural')])
            for band in ('head','tail','tail128'):
                groups(size+'.natural-other.'+band,
                    [e for e in G if e.panel.startswith('natural-other') and band in e.cell])
            groups(size+'.omit_case',[e for e in G if not e.panel.startswith('novel')])
            for panel in sorted({e.panel for e in G}):
                groups(size+'.'+panel,[e for e in G if e.panel==panel])
        if fam in ('cross','holdout'):
            for rate in ('main','rare'):
                B=[e for e in G if '-'+rate in e.name]
                groups(size+'.'+rate,B)
                for lang in ('de','fr','es'):
                    groups(size+'.'+rate+'.'+lang,[e for e in B if e.lang==lang])
                for op in ('Single','Compound'):
                    C=[e for e in B if op in e.name]
                    groups(size+'.'+rate+'.'+op,C)
                    groups(size+'.'+rate+'.'+op+'.on',[e for e in C if e.on])
            for lang in ('de','fr','es'):
                groups(size+'.omit_'+lang,[e for e in G if e.lang!=lang])
                groups(size+'.on.omit_'+lang,[e for e in G if e.on and e.lang!=lang])
contributions=[]
for (run,test,mode,fam),cells in sorted(chunks.items()):
    if fam!='main' or run not in ('direct','reverse'):continue
    W=[e for e in cells if e.witness]
    total=sum(e.weight for e in W)
    all_total=sum(float(r['ns']) for k,r in fixed.items() if k.split('/')[-1].startswith('batch_')==(mode=='B'))
    on=[e for e in W if e.on]
    excess=[e for e in on if int(opportunities[e.name]['extraBytes'])>0]
    others=[e for e in on if int(opportunities[e.name]['extraBytes'])<=0]
    # Cost share of the excess subgroup inside the eligible mix giving zero CPU delta.
    # Retain the observed within-group workload ratios. This is a sensitivity check.
    assert fixed_pct(excess)>0>fixed_pct(others)
    zero=-fixed_pct(others)/(fixed_pct(excess)-fixed_pct(others))
    for key,g in [('on',on),('off',[e for e in W if not e.on]),
                  ('excess',excess),('other',others),
                  ('on.case',[e for e in on if e.panel.startswith('novel')]),
                  ('on.omit_case',[e for e in on if not e.panel.startswith('novel')]),
                  ('short.omit_case',[e for e in W if e.length=='short' and not e.panel.startswith('novel')]),
                  ('short.natural-other',[e for e in W if e.length=='short' and e.panel.startswith('natural-other')]),
                  ('short.natural-other.tail128',[e for e in W if e.panel.startswith('natural-other') and '-short-tail128/' in e.cell])]:
        z=sum(e.weight for e in g)
        diff=sum(e.weight*math.expm1(e.cpu) for e in g)
        related=[opportunities[e.name] for e in g if e.on]
        relevant=len(related)==len(g)
        def aggregate(label):
            return sum(int(r[label]) for r in related) if relevant else ''
        contributions.append(dict(run=run,mode=mode,group=key,n=len(g),fixedCPU=fixed_pct(g),
            witness_share=round(100*z/total,5),all_share=round(100*z/all_total,5),
            witness_pp=round(100*diff/total,5),all_pp=round(100*diff/all_total,5),
            excess_inside_on=round(100*z/sum(e.weight for e in on),3) if key=='excess' else '',
            excess_break_even=round(100*zero,3) if key=='excess' else '',
            bundles=len({r['docs_sha256'] for r in related}) if relevant else '',
            docs=aggregate('docs'),eligible=aggregate('eligible'),proof=aggregate('proof'),
            restart=aggregate('fallback'),dirty=aggregate('edits'),total_B=aggregate('totalBytes'),
            early_B=aggregate('earlyBytes'),repeated_B=aggregate('fallbackBytes')))
write('cost.tsv',contributions)
repeats=[]
signs={}
for e in entries:
    if e.witness:
        assert signs.setdefault((e.panel,e.cell),(e.proof,e.units))==(e.proof,e.units)
for mode in ('S','B'):
    historical={(e.panel,e.cell):e for e in entries if e.witness and e.run=='direct' and e.mode==mode}
    recent={(e.panel,e.cell):e for e in entries if e.run=='reverse' and e.mode==mode}
    assert historical.keys()==recent.keys()
    old={e.cell:e for e in entries if e.run=='holdout' and e.mode==mode}
    for e in entries:
        if e.run=='cross' and e.mode==mode and e.compare=='source12/views11' and 'Compound' in e.name:
            match=e.cell.replace('external/x','external/more-').replace('Compound','-r')
            a=old[match]
            assert (e.proof,e.units)==(a.proof,a.units)
            historical[e.panel,e.cell]=a
            recent[e.panel,e.cell]=e
    for k,b in sorted(recent.items()):
        a=historical[k]
        repeats.append(dict(mode=mode,panel=b.panel,cell=b.cell,family=b.family,on=b.on,ab=pct(a.cpu),ba=pct(b.cpu),
            ab_wall=pct(a.wall),ba_wall=pct(b.wall),both_slower=int(a.cpu>0 and b.cpu>0),
            both_cpu_up=int(a.up and b.up),both_cpu_down=int(a.down and b.down),
            both_dual_up=int(a.both_up and b.both_up),both_dual_down=int(a.both_down and b.both_down)))
write('groups.tsv',summary)
write('repeat.tsv',repeats)
write('cross.tsv',[dict(contrast=e.compare,mode=e.mode,cell=e.cell,on=e.on,cpu=pct(e.cpu),wall=pct(e.wall),
       p0=pct(e.cpus[0]),p1=pct(e.cpus[1]),p2=pct(e.cpus[2]),cpu_cut=pct(e.ct),wall_cut=pct(e.wt),
       cpu_dir=int(e.up)-int(e.down),dual_dir=int(e.both_up)-int(e.both_down),aa_ns=round(e.weight,3))
       for e in entries if e.family=='cross'])
write('hashes.tsv',[dict(label=k,sha256=h) for k,h in sorted(inputs.items())])
