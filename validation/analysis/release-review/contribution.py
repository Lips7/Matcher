"""Descriptive fixed panel cost sensitivity. No substitutions into the registered estimate."""
import sys,csv,math,statistics as st,hashlib
from pathlib import Path
from collections import defaultdict
sys.path.insert(0,'/workspace/Matcher/scripts/perf')
import native_report as n
here=Path(__file__).resolve().parent
root=Path(sys.argv[1]) if len(sys.argv)>1 else here.parents[1]
rr=root/'sixteenth/repeats'
def rows(p):return csv.DictReader(p.open(),delimiter='\t')
def mode(k):return 'batch' if '/batch_' in k else 'single'
weight={r['cell']:float(r['ns']) for r in rows(root/'fifteenth/costs/weights.tsv')}
assert len(weight)==3096
main={r['cell']:r for r in rows(here/'bycell.tsv')}
for k,r in main.items():assert abs(float(r['weight'])-weight[k])<1e-8
def check(p):
    for row in p.read_text().splitlines():
        h,key=row.split('  ',1)
        assert hashlib.sha256((rr/key).read_bytes()).hexdigest()==h
def group(k):
    lang,_,sh=k.split('/')[1].split('-')
    api=k.rsplit('/',1)[1].removeprefix('batch_').removesuffix('_into')
    return lang,sh,'complete' if api in ('find_all','match_ids') else api
check(rr/'preregistered')
print('Costs use fixed per-cell CPU weights. pp are against all 1548 cells of that mode. Comparisons remain separate.')
print('mode series group n panel_weight fixed_cpu fixed_wall cpu_pp wall_pp improved worsened')
with (here/'weighted.tsv').open('w') as f:
    out=csv.writer(f,delimiter='\t',lineterminator='\n')
    out.writerow('mode series group n panel_weight_pct fixed_cpu_pct fixed_wall_pct cpu_pp wall_pp geo_cpu_pct better worse lower_both higher_both'.split())
    for m in ['single','batch']:
        sample={k for k in main if mode(k)==m}
        total=sum(w for k,w in weight.items() if mode(k)==m)
        panel={}
        for tag in ['s12','f13','s16','sw1','sw2']:
            panel[tag]={k:(float(main[k][tag+'_cpu'])/100,float(main[k][tag+'_wall'])/100,int(main[k][tag+'_direction'])) for k in sample if main[k][tag+'_cpu']}
        plan={}
        for row in (rr/'config').read_text().splitlines():
            tag,a,b=row.split()
            path=rr/'runs'/f'{m}-{tag}.tsv'
            if not path.with_suffix('.sha256').exists():continue
            check(path.with_suffix('.sha256'))
            raw=n.read(path,plan=plan)
            assert raw.keys()==sample
            for r in rows(path):
                assert (r['units_per_pass'],r['proof'])==(main[r['cell']]['units'],main[r['cell']]['proof'])
            if tag=='aa':noise=n.drift(raw)
            s=1 if b=='solid16' else -1
            panel[tag]={}
            for k,v in raw.items():
                vals=[(s*c,s*w) for c,w in v]
                panel[tag][k]=(*[math.expm1(st.median(x)) for x in zip(*vals)],n.direction(vals,noise))
        groups=defaultdict(set)
        for k in sample:
            lang,sh,api=group(k)
            if lang=='ru':groups['ru'].add(k);continue
            if api=='is_match':groups['is_match'].add(k);continue
            for name in ['selected',sh[:4],lang,lang+'-'+sh[:4],lang+'-'+sh]+(['no_hi','no_hi-'+sh[:4]] if lang!='hi' else []):
                groups[name].add(k)
                groups[name+'-'+api].add(k)
        for tag,obs in panel.items():
            for name,cells in sorted(groups.items()):
                if not cells.issubset(obs):continue
                den=sum(weight[k] for k in cells)
                nums=[sum(weight[k]*obs[k][i] for k in cells) for i in (0,1)]
                geo=math.expm1(st.mean(math.log1p(obs[k][0]) for k in cells))
                values=[den/total,nums[0]/den,nums[1]/den,nums[0]/total,nums[1]/total,geo]
                line=[m,tag,name,len(cells),*(f'{100*v:.4f}' for v in values),sum(obs[k][0]<0 for k in cells),sum(obs[k][0]>0 for k in cells),*(sum(obs[k][2]==d for k in cells) for d in (-1,1))]
                out.writerow(line)
                if name in {'selected','no_hi','hi','no_hi-head','no_hi-tail','he-tail128','ar-tail128'} and tag in {'s16','sw1','ab','ba','br'}:
                    print(*line[:9],*line[10:12])
