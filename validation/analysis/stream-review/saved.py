"""Read completed saved A/B panels. Keep panel-specific A/A thresholds."""
from pathlib import Path
from statistics import median
import sys,csv,math,collections
root=Path(__file__).resolve().parent
sys.path.insert(0,'/workspace/Matcher/scripts/perf')
import native_report as n
with (root/'routes.tsv').open() as f: routes={r['name']:r for r in csv.DictReader(f,delimiter='\t')}
rows={}
snapshot={tuple(line.split("\t")) for line in (root/"saved-panels.tsv").read_text().splitlines()}
seen=set()
for kind, variants in [('wider','stream11 labels11'),('probe','mask11 bounds11 views11')]:
 for v in variants.split():
    for marker in sorted((root.parent/kind/'runs').glob(f'*-{v}.done')):
        panel=marker.name.removesuffix(f'-{v}.done')
        if (v,panel) not in snapshot:continue
        seen.add((v,panel))
        assert marker.with_name(panel+'-aa.done').is_file()
        plan={};base={}
        ctrl=n.read(marker.with_name(panel+'-aa.tsv'),plan=plan)
        vals=n.read(marker.with_suffix('.tsv'),plan=plan,baselines=base)
        assert ctrl.keys()==vals.keys()
        threshold=n.drift(ctrl)
        for key,pairs in vals.items():
            if not key.startswith('external/'):continue
            _,name,method=key.split('/')
            method=method.partition('@')[0]
            if name not in routes:continue
            mode='batch' if method.startswith('batch_') else 'complete' if method in ('match_ids_into','find_all_into') else 'early'
            row=routes[name]

            rows[v,key,panel]=name,method,mode,panel,pairs,base[key],n.direction(pairs,threshold)
assert snapshot==seen, snapshot-seen
with (root/'saved.tsv').open('w') as out:
 print('variant panel name route method mode cpu wall flag'.replace(' ','\t'),file=out)
 for (v,key,_),(name,method,mode,panel,pairs,_,sgn) in sorted(rows.items()):
    cpu,wall=map(median,zip(*pairs))
    print(v,panel,name,routes[name]['route'],method,mode,f'{100*math.expm1(cpu):.2f}',f'{100*math.expm1(wall):.2f}',sgn,sep='\t',file=out)
def summary(label,select):
    for v in ['stream11','mask11','labels11','bounds11','views11']:
        for mode in ['complete','batch','early']:
            sample={};base={};signs=collections.Counter()
            for (var,key,_),(name,method,typ,panel,pairs,b,sgn) in rows.items():
                if var==v and typ==mode and select(name,routes[name],panel):
                    sample[key]=pairs;base[key]=b;signs[sgn]+=1
            if sample:
                f,c,cpu,wall,*_=n.summarize(sample,(0,0))
                unit,uwall,*_=n.cost_mix(sample,base,replay=False)
                print(f'{label:19} {v:9} {mode:8} {f:3} {c:4} {cpu:+7.2%} {wall:+7.2%} {unit:+7.2%} {uwall:+7.2%} {signs[-1]:3} {signs[1]:3}')
print('set                 variant   mode     fix APIs    gCPU   gWall    unit   uWall   -   +')
for label,names in {
 'Greek+Rus tail128':'el-long-tail128 ru-long-tail128',
 'Greek+Rus head128':'el-long-head128 ru-long-head128',
 'Greek+Rus head512':'el-long-head512 ru-long-head512',
 'Ko long tail512':'ko-long-tail512',
 'Ko long tail2048':'ko-long-tail2048',
 'Ko long head2048':'ko-long-head2048',
 'Greek long tail2048':'el-long-tail2048',
 'JNI+PyO3 mix128':'held-jni-mix128 held-pyo-mix128'}.items():summary(label,lambda name,r,p:name in names.split())
summary('natural other',lambda name,r,p:p.startswith('natural-other'))
summary('natural CJK',lambda name,r,p:p.startswith('natural-cjk'))
summary('CJK nonDFA',lambda name,r,p:p.startswith('natural-cjk') and r['route']=='nonDfa')
summary('held quads',lambda name,r,p:p.startswith('held-') and r['route']=='quads')
summary('held control',lambda name,r,p:p.startswith('held-') and r['route']=='folded')
summary('case variety',lambda name,r,p:p.startswith('novel-') and int(r['admit']))
for suffix in ['localized','exceptions','choices','case24','case128','case512']:
    summary('Long '+suffix,lambda name,r,p:name.endswith('-long-'+suffix) and int(r['admit']))
