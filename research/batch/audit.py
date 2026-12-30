"""Read R26 raw clocks and fixture bytes. No timings or historical cost weights."""
import csv
import hashlib
import itertools
import json
import math
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path
from statistics import fmean, median

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
assert __debug__ and sys.argv[1:] in ([],['scratch27']), 'python3 -B audit.py [scratch27]'
R27 = len(sys.argv)>1
PREFIX = 'scratch27-' if R27 else ''
KIT = HERE/'kit' if R27 else ROOT/'twentysixth/batch/kit'
FULL = KIT/'full'
RAW = FULL/'raw'
WORKERS = ('solid16','joint26','scratch27') if R27 else ('solid16','borrow26','solo26')
APIS = ('batch_match_ids', 'batch_find_all')
MODES = ('rows', 'batch')
P = (0,1)
CLOCKS = ('cpu','wall')
PINS = {}


def sha(path):
    key = str(path.relative_to(ROOT.parent.parent))
    value = hashlib.sha256(path.read_bytes()).hexdigest()
    assert PINS.setdefault(key, value) == value
    return value


def records(path):
    sha(path)
    with path.open(newline='') as f:
        return list(csv.DictReader(f, delimiter='\t'))


def write(name, rows):
    with (HERE/(PREFIX+name)).open('w', newline='') as f:
        w = csv.DictWriter(f, fieldnames=rows[0], delimiter='\t', lineterminator='\n')
        w.writeheader()
        w.writerows(rows)


def stable(name):
    return hashlib.sha256(('pair-gap/v1/' + name).encode()).hexdigest()


def validate():
    cfg = json.loads((FULL/'config.json').read_text())
    sha(FULL/'config.json')
    assert (KIT/'all.done').is_file()
    assert cfg['kit_sha'] == sha(KIT/'SHA256SUMS')
    assert (cfg['pairs'],cfg['blocks'],cfg['scope'],cfg['apis'],cfg['ms'],cfg['cpus']) == (2,4,'all','complete',3,[1,3])
    for name in ('SHA256SUMS','inputs.sha256'):
        for line in (KIT/name).read_text().splitlines():
            digest, file = line.split('  ',1)
            assert sha(KIT/file) == digest
    assert cfg['worker_sha'] == {w:sha(ROOT.parent/'batchlab'/('profile-on-'+w)) for w in WORKERS}
    assert len(set(cfg['worker_sha'].values())) == 3
    assert sha(KIT/'plan.tsv') == sha(ROOT/'twentythird/replay/plan.tsv')
    for worker in WORKERS[1:]:
        d = ROOT/('twentyseventh' if worker=='scratch27' else 'twentysixth')
        patch = d/(worker+'-all.patch')
        if worker=='joint26':
            src = subprocess.check_output(['git','-C',str(ROOT.parent.parent/'Matcher'),'diff','--abbrev=8','2eb0cb37','74e6c8ea','--','matcher_rs/src'])
            sha(patch)
            assert src == patch.read_bytes().split(b'diff --git a/matcher_rs/tests/')[0]
        else:
            assert sha(patch) == sha(d/'batch'/patch.name)
        log = d/(worker+'-isolated.log')
        sha(log)
        passed = {'joint26':319, 'scratch27':320}.get(worker,312)
        assert f'test result: ok. {passed} passed; 0 failed' in log.read_text()
    sha(KIT/'full-report.txt')
    rows = records(KIT/'plan.tsv')
    assert len(rows) == 93 and {r['fixture'] for r in rows} == {p.name for p in RAW.iterdir()}
    cpus = {h:cfg['cpus'][i%2] for i,h in enumerate(sorted({r['rules_sha'] for r in rows}, key=stable))}
    for r in rows:
        r['cpu'] = str(cpus[r['rules_sha']])
    # Check selector and CPU compatibility only. Never read prior timing values for pooling.
    prior = ROOT/'fifteenth'
    cpu_main = {(r['panel'],r['cell']):r['cpu'] for r in records(prior/'costs/weights.tsv')}
    cpu_gap = {(r['fixture'],r['api']):r['cpu'] for r in records(prior/'audit-gap/full/programs.tsv')
               if r['clock']=='cpu' and r['worker']=='views11'}
    overlap = Counter()
    for r,api in itertools.product(rows,APIS):
        assert cpu_gap[r['fixture'],api] == r['cpu']
        key = (r['panel'],f"external/{r['fixture']}/{api}")
        overlap['absent' if key not in cpu_main else 'same' if cpu_main[key]==r['cpu'] else 'other'] += 1
    assert overlap=={'absent':18,'same':12,'other':156}
    return rows


def collect(r):
    name = r['fixture']
    path = RAW/name/'samples.tsv'
    assert sha(path) == (RAW/name/'digest').read_text().strip()
    source = records(path)
    data = iter(source)
    target = 3_000_000
    series = {}

    def read(block,slot,arm):
        row = next(data)
        w,m,j = arm
        want = (name,api,r['cpu'],'24',str(pair),str(block),str(slot),w,m,str(j),api+'@'+m+':24',str(passes),r['docs'],r['proof'])
        assert tuple(row.values())[:-2] == want, (want,row)
        values = [int(row[c+'_ns']) for c in CLOCKS]
        assert min(values) > 0
        return values

    for api in APIS[::(-1 if int(stable(name),16)%2 else 1)]:
        seed = int(stable(name+'/'+api),16)
        for pair in P:
            arms = list(itertools.product(WORKERS,MODES,P))
            def order(block):
                shift = 4*((seed+block//2)%3)
                sides = arms[shift:]+arms[:shift]
                return sides[::(-1 if (seed//3+pair+block)%2 else 1)]
            passes = 1
            step = -1
            while True:
                fastest = min(read(step,i,arm)[0] for i,arm in enumerate(order(0)))
                if fastest >= target//2:
                    passes = max(1,round(passes*target/fastest))
                    break
                passes *= min(128,max(2,target//fastest))
                step -= 1
            for block in range(4):
                first = order(block)
                visits = [read(block,i,a) for i,a in enumerate(first+first[::-1])]
                for col,clock in enumerate(CLOCKS):
                    scale = 2*passes*int(r['docs'])
                    series[api,clock,pair,block] = {
                        arm:(visits[i][col]+visits[23-i][col])/scale for i,arm in enumerate(first)}
    assert next(data,None) is None
    return series, len(source)-384


def scope(plan):
    path = ROOT.parent.parent/'Matcher/matcher_rs/process_map/NORMALIZE.txt'
    assert sha(path)=='213d1eb579b7b88cdd1ddf6eb20234c66d3a958b58e8c07bfc799ab85dae3ca3'
    edits = {x.split('\t')[0] for x in path.read_text().splitlines() if not x.split('\t')[0].isascii()}
    # The old "accepted" label describes batch13. Recount the R26 static row guard.
    old = {x['fixture']:x for x in records(ROOT/'twentythird/lane-analysis/blocks.tsv')}
    shapes = {}
    path = ROOT/'thirteenth/batch13-census.txt'
    sha(path)
    for line in path.read_text().splitlines():
        if line.startswith('STAT ') and not line.endswith(' none'):
            _,name,q,fold,direct,limits,nonascii,masks,uncounted,*rest = line.split()
            if name in old:
                assert (q,fold,direct,nonascii,uncounted) == ('1','1','0','0','1')
                shapes[name] = int(masks)
    rows = []
    for r in plan:
        name = r['fixture']
        def load(k):
            path = ROOT.parent/r['data']/'external'/(name+'.'+k)
            assert sha(path)==r[k+'_sha']
            entries = path.read_text().removesuffix('\n').split('\n')
            assert len(entries) == int(r[k])
            return entries
        docs = load('docs')
        load('rules')
        c = Counter()
        for i in range(0,len(docs),24):
            chunk = docs[i:i+24]
            c['calls'] += 1
            for doc in chunk:
                n = len(doc.encode())
                edited = not edits.isdisjoint(doc)
                c['empty'] += n==0
                c['edited'] += edited
                c['long'] += n>=4096
                c['stable'] += n>0 and n<4096 and not edited
                key = 'small' if len(chunk)<8 else 'length' if not 4<=n<=131 else 'edit' if edited else 'active'
                c[key] += 1
        assert c['active'] == int(old[name]['newRows'])
        rows.append(dict(fixture=name,width=r['width'],source=r['panel'] if r['width']=='software' else name.split('-')[0],
                         mask=shapes[name],docs=len(docs),batch13=int(r['accepted']),
                         **{k:c[k] for k in ('calls','small','length','edit','active','stable','edited','long','empty')}))
    write('scope.tsv',rows)
    for width in ('short','medium','software'):
        group = [r for r in rows if r['width']==width]
        print(width,len(group),*(k+'='+str(sum(x[k] for x in group)) for k in list(group[0])[3:]))
    return {x['fixture']:x for x in rows}


def metrics(block,w):
    x,y,a,b = [block[w,m,j] for m in MODES for j in P]
    return dict(row_ns=(x+y)/2,batch_ns=(a+b)/2,gap_ns=((a+b)-(x+y))/2,
                gap=(math.log(a/x)+math.log(b/y))/2,aa_row=math.log(y/x),aa_batch=math.log(b/a))


def delta(u,v):
    return dict(base_ns=u['batch_ns'],base_row_ns=u['row_ns'],row=math.log(v['row_ns']/u['row_ns']),
                batch=math.log(v['batch_ns']/u['batch_ns']),net=v['gap']-u['gap'],
                row_ns=v['row_ns']-u['row_ns'],batch_ns=v['batch_ns']-u['batch_ns'],net_ns=v['gap_ns']-u['gap_ns'],
                aa_row=v['aa_row']-u['aa_row'],aa_batch=v['aa_batch']-u['aa_batch'],
                aa_net=(v['aa_batch']-v['aa_row'])-(u['aa_batch']-u['aa_row']))


def fold(rows):
    return {k:median(x[k] for x in rows) for k in rows[0]}


def pct(value):
    return 100*math.expm1(value)


def compare(plan,geom):
    def key(x):
        return tuple(x[k] for k in ('fixture','api','clock','base','candidate'))
    pairs = {(*key(x),int(x['pair'])):x for x in records(FULL/'pairs.tsv')}
    details = {key(x):x for x in records(FULL/'details.tsv')}
    assert len(pairs)==2232 and len(details)==1116
    programs = {(x['fixture'],x['api'],x['clock'],x['worker']):x for x in records(FULL/'programs.tsv')}
    assert len(programs)==1116
    rows = []
    warmups = 0
    clocks = Counter()
    for r in plan:
        name = r['fixture']
        samples,n = collect(r)
        warmups += n
        clocks[r['cpu']] += 384
        for api,clock in itertools.product(APIS,CLOCKS):
            blocks = {(p,b,w):metrics(samples[api,clock,p,b],w) for p,b,w in itertools.product(P,range(4),WORKERS)}
            for w in WORKERS:
                values=fold([fold([blocks[p,b,w] for b in range(4)]) for p in P])
                source=programs.pop((name,api,clock,w))
                for k,v in values.items():
                    assert abs((v if k.endswith('_ns') else pct(v))-float(source[k if k.endswith('_ns') else k+'_pct'])) < 1e-7
            for base,candidate in itertools.combinations(WORKERS,2):
                index = (name,api,clock,base,candidate)
                groups = [fold([delta(blocks[p,b,base],blocks[p,b,candidate]) for b in range(4)]) for p in P]
                cell = fold(groups)
                source = details.pop(index)
                for obs,check in [(cell,source)]+[(groups[p],pairs.pop((*index,p))) for p in P]:
                    assert check['cpu']==r['cpu']
                    for k,field in [('row','row_pct'),('batch','batch_pct'),('net','diff_pct'),('aa_row','aa_row_pct'),('aa_batch','aa_batch_pct')]:
                        assert abs(pct(obs[k])-float(check[field])) < 1e-8
                    assert abs(obs['net_ns']-float(check['diff_ns'])) < 1e-7
                    assert abs(obs['base_ns']-float(check['base_batch_ns'])) < 1e-7
                extra = {k+str(p):groups[p][k] for k in ('row','batch','net','net_ns') for p in P}
                rows.append(dict(**{k:geom[name][k] for k in ('fixture','width','source','mask','docs','active')},
                                 api=api,clock=clock,base=base,candidate=candidate,cpu=r['cpu'],
                                 **cell,**extra,gate=int(source['direction']),both=int(source['both'])))
    assert not pairs and not details and not programs and sum(clocks.values())==35712
    print('Verified',sum(clocks.values()),'timed slots,',warmups,'calibration slots, clocks per CPU',dict(clocks))
    return rows


def p90(xs):
    xs = sorted(map(abs,xs))
    return xs[(9*len(xs)-1)//10]


def flags(points):
    groups = defaultdict(list)
    for x in points:
        groups[x['width'],x['clock'],x['base'],x['candidate']].append(x)
    flags={(x['fixture'],x['api'],x['clock'],x['base'],x['candidate']):x['gate'] for x in points}
    for group in groups.values():
        row,batch,net = [p90(x[k] for x in group) for k in ('aa_row','aa_batch','aa_net')]
        for x in group:
            def mark(limit):
                return next((s for s in (-1,1) if all(s*x['net'+str(p)]>limit and s*x['net_ns'+str(p)]>0 for p in P)),0)
            assert mark(max(row,batch))==x['gate']
            other = flags[x['fixture'],x['api'],'cpu' if x['clock']=='wall' else 'wall',x['base'],x['candidate']]
            assert x['both']==(other if other==x['gate'] else 0)
            x.update(aa_gate=pct(max(row,batch)),aa_net_gate=pct(net),strict=mark(max(row,batch,net)))


def summarize(group):
    def geo(key,rows=group):
        return pct(fmean(x[key] for x in rows))
    def relative(k,base):
        return 100*sum(x[k] for x in group)/sum(x[base] for x in group)
    def consistent(k,s):
        return sum(all(s*x[k+str(p)]>0 for p in P) for x in group)
    sources = {x['source'] for x in group}
    drops = [[x for x in group if x['source']!=s] for s in sources] if len(sources)>1 else [group]
    return dict(cells=len(group),**{k:geo(k) for k in ('row','batch','net','row0','row1','batch0','batch1','net0','net1')},
                **{k:fmean(x[k] for x in group) for k in ('row_ns','batch_ns','net_ns')},
                unit_row=relative('row_ns','base_row_ns'),unit_batch=relative('batch_ns','base_ns'),
                unit_net=relative('net_ns','base_ns'),docs_net=100*sum(x['net_ns']*x['docs'] for x in group)/sum(x['base_ns']*x['docs'] for x in group),
                **{k+'_'+desc:consistent(k,s) for k in ('batch','net') for desc,s in [('wins',-1),('losses',1)]},
                **{k+'_'+desc:sum(x[k]==s for x in group) for k in ('gate','both','strict') for desc,s in [('wins',-1),('losses',1)]},
                **{k+'_'+desc:f(geo(k,g) for g in drops) for k in ('batch','net') for desc,f in [('lo',min),('hi',max)]})


def aggregate(points):
    groups = defaultdict(list)
    original = {(r['base'],r['candidate'],r['clock'],r['group'],r['api']):r for r in records(FULL/'summary.tsv')}
    for x in points:
        w = x['width']
        slices = ['all',w,w+'/source='+x['source'],w+'/mask='+str(x['mask']),w+'/cpu='+x['cpu']]
        if w!='software':
            slices.append('ordinary')
        for name,api in itertools.product(slices,('complete',x['api'])):
            groups[x['base'],x['candidate'],x['clock'],name,api].append(x)
    result = []
    for k,rows in sorted(groups.items()):
        data = summarize(rows)
        if '/' not in k[3] and k[3]!='all':
            ref = original[k]
            for a,b in [('row','row_pct'),('batch','batch_pct'),('net','relative_pct'),('net_ns','diff_ns'),('unit_net','unit_pct'),('docs_net','docs_pct'),
                        ('gate_wins','lower'),('gate_losses','higher'),('both_wins','both_lower'),('both_losses','both_higher')]:
                assert abs(data[a]-float(ref[b]))<1e-7
        result.append(dict(zip(('base','candidate','clock','group','api'),k),**data))
    return result


if __name__=='__main__':
    plan=validate()
    geom=scope(plan)
    points=compare(plan,geom)
    flags(points)
    report=aggregate(points)
    write('cells.tsv',points)
    write('summary.tsv',report)
    print('base candidate group api cells row batch net batch0 batch1 net0 net1 net_ns unit_batch unit_net batch_wins batch_losses gate_wins gate_losses both_wins both_losses')
    for r in report:
        if r['clock']=='cpu' and '/' not in r['group']:
            print(*(r[k] for k in ('base','candidate','group','api','cells')),
                  *(f'{r[k]:+.2f}' for k in ('row','batch','net','batch0','batch1','net0','net1','net_ns','unit_batch','unit_net')),
                  *(r[k] for k in ('batch_wins','batch_losses','gate_wins','gate_losses','both_wins','both_losses')))
    (HERE/(PREFIX+'input.sha256')).write_text(''.join(f'{h}  {k}\n' for k,h in sorted(PINS.items())))
