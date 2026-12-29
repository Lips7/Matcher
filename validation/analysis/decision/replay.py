"""Offline post-hoc decomposition. Only reads archived tables. Run with python3 -B."""
import csv, math, statistics, sys
from pathlib import Path
from types import SimpleNamespace as Cell
from hashlib import sha256

F = Path(__file__).resolve().parents[1]
P, E, O = F/'pipeline', F/'evidence', F.parent
sys.path.insert(0, str(O.parent.parent/'Matcher/scripts/perf'))
import native_report as n

def read(p):
    with p.open() as f:
        yield from csv.DictReader(f, delimiter='\t')

screen = {r['name']: r for r in read(P/'screen.tsv')}
paths = {r['name']: r for r in read(P/'paths.tsv') if r['backend']=='VBMI'}
pilot = {r['fixture'] for r in read(P/'exposure.tsv')}
assert len(screen)==387 and len(paths)==126 and len(pilot)==27
assert set(paths)=={k for k,v in screen.items() if v['why']=='long_keys'}
assert pilot=={k for k,v in screen.items() if v['why']=='pilot'}
weights = {r['cell']:r for r in read(O/'fifteenth/costs/weights.tsv')}
assert len(weights)==3096
def med(pair, clock=0): return statistics.median(p[clock] for p in pair)

def load():
    cells = []
    digests = {}
    panels={p.stem for p in (E/'plans').glob('*.txt')}
    for panel in sorted(panels):
        table, plan, aa_base = {}, {}, {}
        for side in ('aa','raw14','mask14','batch13'):
            root = O/'thirteenth/packets' if side=='batch13' else E
            path = root/'runs'/f'{panel}-{side}.tsv'
            base, candidate, schedule = [line.split()[0] for line in path.with_suffix('.digests').read_text().splitlines()]
            assert digests.setdefault('aa',base)==base and digests.setdefault(side,candidate)==candidate
            assert schedule==sha256((root/'plans'/f'{panel}.txt').read_bytes()).hexdigest()
            table[side] = n.read(path,plan=plan,baselines=aa_base if side=='aa' else None)
            if side!='batch13': assert set(table[side])==set((E/'plans'/f'{panel}.txt').read_text().splitlines())
        assert all(d.keys()==table['aa'].keys() for d in table.values())
        noise = n.drift(table['aa'])
        ids = {r['cell']:(r['units_per_pass'],r['cpu'],r['proof']) for r in read(E/'runs'/f'{panel}-aa.tsv')}
        for k,aa in table['aa'].items():
            _,fixture,api = k.split('/')
            batch = api.startswith('batch_')
            api = api.removeprefix('batch_').removesuffix('_into')
            if batch and panel.endswith('-eval'): continue
            ordinary = fixture in screen and not panel.startswith('unseen')
            if ordinary:
                w = weights[k]
                assert (w['units'],w['cpu'],w['proof']) == ids[k] and w['panel']==panel
                weight = float(w['ns'])
            else:
                units,baseline=aa_base[k]
                weight=baseline[0]/units
            s = screen.get(fixture,{})
            raw=paths.get(fixture)
            group = ('pilot' if fixture in pilot else 'used' if raw and int(raw['usable']) else
                     'unusable' if raw and int(raw['admitted']) else 'bypass' if raw else s.get('why','extra'))
            assert len(aa)==2
            cells.append(Cell(key=k, panel=panel, ordinary=ordinary, batch=batch, fixture=fixture, api=api,
                complete=api in ('find_all','match_ids'), weight=weight, units=int(ids[k][0]),
                group=group, size=int(s.get('keys',0)), band=s.get('band',fixture.split('-')[-1]),
                width=s.get('width',''), lang=fixture.split('-')[0], noise=noise,
                values={side:d[k] for side,d in table.items()}))
    assert len(cells)==len(set((c.panel,c.key) for c in cells))==4088, len(cells)
    return cells

def avg(S, f, replay=False):
    def w(c): return c.weight*(c.units if replay else 1)
    return sum(w(c)*f(c) for c in S)/sum(w(c) for c in S)

def score(S, v, mode, group, denom):
    if not S: return
    def cost(side,clock=0,pair=None):
        def val(c):
            d=c.values[side]
            return math.expm1(med(d,clock) if pair is None else d[pair][clock])
        return val
    fast=sum(n.direction(c.values[v],c.noise)==-1 for c in S)
    slow=sum(n.direction(c.values[v],c.noise)==1 for c in S)
    neg=sum(all(p[0]<-c.noise[0] for p in c.values[v]) for c in S)
    pos=sum(all(p[0]>c.noise[0] for p in c.values[v]) for c in S)
    share=sum(c.weight for c in S)/denom if denom else 0
    cpu=avg(S,cost(v))
    values=[math.expm1(statistics.mean(med(c.values[v]) for c in S)),
            cpu,avg(S,cost(v,1)),avg(S,cost(v,0,0)),avg(S,cost(v,0,1)),avg(S,cost(v),True),
            avg(S,cost('aa')),avg(S,cost('batch13')) if mode=='S' else math.nan,share,cpu*share]
    print(v,mode,group,len(S),*(f'{x*100:+.2f}' for x in values),neg,pos,fast,slow)

def show(cells,v,mode):
    D=[c for c in cells if c.batch==(mode=='B')]
    base=[c for c in D if c.ordinary]
    target='pilot' if v=='mask14' else 'used'
    full=[c for c in base if c.complete]
    on=[c for c in full if c.group==target]
    off=[c for c in full if c.group!=target]
    def report(name,S,ref=full):
        score(S,v,mode,name,sum(c.weight for c in ref))
    report('all',base,base)
    report('complete',full)
    for name,S in [('on',on),('off',off),('complete',full)]:
        report(name+'.all',S)
        for width in ('short','medium','long'):
            R=[c for c in S if c.width==width]
            report(name+'.'+width,R)
        for api in ('match_ids','find_all'):
            report(name+'.'+api,[c for c in S if c.api==api])
    for g in ('pilot','remap','unfolded','used','unusable','bypass'):
        report('group.'+g,[c for c in full if c.group==g])
    for width in ('short','medium','long'):
        for band in sorted({c.band for c in full if c.group in ('pilot','remap','used','unusable','bypass')}):
            report(width+'.'+band,[c for c in full if c.band==band and c.width==width])
        for panel in sorted({c.panel for c in on}):
            report(width+'.'+panel,[c for c in on if c.panel==panel and c.width==width])
        for lang in sorted({c.lang for c in on}):
            report(width+'.omit-'+lang,[c for c in on if c.lang!=lang and c.width==width])
        for group in ('low','high'):
            report(width+'.'+group,[c for c in on if c.width==width and (c.size<=128)==(group=='low')])
    for api in ('is_match','find'):
        report('target-fixtures.'+api,[c for c in base if c.api==api and (c.fixture in (pilot if v=='mask14' else paths))],base)
    for prefix in ['unseen','held','books','vocab']:
        controls=[c for c in D if c.panel.startswith(prefix)]
        report(prefix+'.all',controls,[])
        comp=[c for c in controls if c.complete]
        report(prefix+'.full',comp,[])
        for band in sorted({c.band for c in comp}):
            report(prefix+'.'+band,[c for c in comp if c.band==band],[])
        if prefix=='held':
            report('held.mix',[c for c in comp if c.band.startswith('mix')],[])
            for panel in sorted({c.panel for c in comp}):
                report(panel+'.mix',[c for c in comp if c.band.startswith('mix') and c.panel==panel],[])
if __name__=='__main__':
    C=load()
    print('variant mode group n gCPU CPU wall cpu0 cpu1 replayCPU aaCPU batch13singleCPU share_pp contrib_pp CPUlower CPUhigher bothLower bothHigher')
    for v in ('raw14','mask14'):
        for mode in ['S','B']: show(C,v,mode)
