import sys,math,csv
from collections import defaultdict
import native_report as n
from statistics import median
from pathlib import Path
from trace_summary import read,summarize
here=Path(__file__).resolve().parent
def stat(samples,base,noise):
    f,count,c,w,fast,slow=n.summarize(samples,noise)
    unit,wunit,*_=n.cost_mix(samples,base,replay=False)
    replay,wreplay,*_=n.cost_mix(samples,base,replay=True)
    return f'{f:2} {count:3} {c:+7.2%} {w:+7.2%} {unit:+7.2%} {wunit:+7.2%} {replay:+7.2%} {wreplay:+7.2%} {fast:2} {slow:2}'
def report(panel,v,agg):
    plan={};base={}
    aa=n.read(here/'runs'/f'{panel}-aa.tsv',plan=plan)
    noise=n.drift(aa)
    samples=n.read(here/'runs'/f'{panel}-{v}.tsv',plan=plan,baselines=base)
    assert set(samples)==set((here/'plans'/f'{panel}.txt').read_text().splitlines())
    print(f'{panel}-{v} A/A p90 CPU {math.expm1(noise[0]):.2%} wall {math.expm1(noise[1]):.2%}')
    print('group                     fixtures n    gcpu   gwall    unit   wunit  replay wreplay  -  +')
    def show(name,rows):
        if rows:print(f'{name:29} {stat(rows,base,noise)}')
    show('all',samples)
    if panel=='replay':
        for mode in ['cycle','group']:
            for length in ['medium','long']:
                show(f'{mode} {length}',{k:x for k,x in samples.items() if mode in k and length in k})
    if v=='nf':
        for length in ['medium','long']:
            for name in ['head','tail','mix','shuffle']:
                show(f'{name} {length}',{k:x for k,x in samples.items() if length in k and name in k and agg[k]['full'] and ('shuffle' not in k or name=='shuffle')})
    for api in ['', 'find_all_into','is_match']:
        rows={k:x for k,x in samples.items() if k.endswith(api)}
        if api: show(api,rows)
        rows2={k:x for k,x in rows.items() if (agg[k]['full'] if v=='nf' else (agg[k]['index'].startswith('dense.') and agg[k]['walk']))}
        if not api:show('unchanged route',{k:x for k,x in rows.items() if k not in rows2})
        show(api+' scalar',rows2)
        for sz in ['2048','256']:
            for length in ['','short','medium','long']:
                sub={k:x for k,x in rows2.items() if length in k and sz+'/' in k}
                show(f'{api} scalar {sz} {length}',sub)
    raw=defaultdict(list)
    with (here/'runs'/f'{panel}-{v}.tsv').open() as f:
        for r in csv.DictReader(f,delimiter='\t'):
            raw[r['cell']].append((int(r['side']), int(r['cpu_ns'])/(int(r['passes'])*int(r['units_per_pass'])),int(r['wall_ns'])/int(r['cpu_ns'])))
    with (here/'results'/f'{panel}-{v}.tsv').open('w') as f:
        out=csv.writer(f,delimiter='\t',lineterminator='\n')
        out.writerow('cell index walk full docs steps accept base_cpu_ns candidate_cpu_ns cpu_pct wall_pct direction pair_cpu_pct p90_wall_cpu'.split())
        for k,x in sorted(samples.items()):
            doc_count,clocks=base[k]
            cpu,cpu_b=[median(t for side,t,ratio in raw[k] if side==i) for i in [0,1]]
            p90=sorted(r for _,_,r in raw[k])[(9*len(raw[k])-1)//10]
            c,w=map(math.expm1,map(median,zip(*x)));d=agg[k]
            out.writerow([k,d['index'],d['walk'],d['full'],d['docs'],round(d['steps'],2),round(d['accept'],2),round(cpu,2),round(cpu_b,2),round(c*100,2),round(w*100,2),n.direction(x,noise),','.join(f'{math.expm1(a)*100:+.1f}'for a,_ in x),round(p90,2)])
if __name__=='__main__':
    agg=summarize(read('dense'))
    for key in sys.argv[1:]:
        panel,v=key.split('-',1)
        data=agg
        if panel=='perturb':data=summarize(read('perturb'))
        if panel=='replay':
            data={k.replace('/find_all_into',f'-{mode}/find_all_into'):dict(r,docs=4*r['docs'],walk=4*r['walk']) for k,r in agg.items() if k.endswith('/find_all_into') for mode in ['cycle','group']}
        report(panel,v,data)
