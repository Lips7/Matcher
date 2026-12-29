"""Join each fixture to archived paired medians. No execution timing here."""
from pathlib import Path
import math,sys,csv
from collections import Counter, defaultdict
from statistics import median, mean
root=Path(__file__).resolve().parent
sys.path.insert(0,str(root.parent/'scale-inspect/scripts/perf'))
import native_report as n
def stats(name):
    layout,base={},{}
    aa=n.read(root.parent/'runs'/f'{name}-aa.tsv',plan=layout)
    tab=n.read(root.parent/'runs'/f'{name}-polish.tsv',plan=layout,baselines=base)
    drift=n.drift(aa)
    print(name,'AA',*[round(math.expm1(x)*100,2) for x in drift])
    return {cell.split('/')[1]:(*(100*math.expm1(median(v)) for v in zip(*pairs)),n.direction(pairs,drift),base[cell][1][0]/base[cell][0],base[cell][0]) for cell,pairs in tab.items() if cell.endswith('/match_ids_into')}
a,b=stats('scale-ids'),stats('scale-others')
def read(name):
    with (root/f'{name}.tsv').open() as f:yield from csv.DictReader(f,delimiter='\t')
plans=defaultdict(dict);docs=defaultdict(Counter)
for row in read('plans'):plans[row['case'],row['mode']][row['group']]=row
for row in read('docs'):
    c=docs[row['case'],row['mode']]
    c.update({k:int(v) for k,v in row.items() if k not in ('case','mode','doc')})
    c['n']+=1
rows=[]
for case in sorted(a):
    lang,size,family=case.split('-')
    orig=plans[case,'old'];pol=plans[case,'new'];old=docs[case,'old'];new=docs[case,'new']
    x,y=orig['0'],orig['1'];z=pol.get('C',{})
    assert a[case][-1]==old['n']==new['n']
    def route(g):return g.get('index','-')+('*' if g.get('filtered')=='1' else '')
    row=dict(case=case,lang=lang,length=int(size),family=family,documents=old['n'],cpu=a[case][0],wall=a[case][1],prior_cpu=b[case][0],screen=a[case][2],prior_screen=b[case][2],reference_ns=a[case][3],plan=pol['0']['input'],old_route=route(x)+'+'+route(y),new_route=route(z),old_masks_available=int(x["masks"])+int(y["masks"]),old_anchors=x['anchors']+y['anchors'],old_table=int(x['bytes'])+int(y['bytes']),new_table=int(z.get('bytes',0)),retained_raw_keys=z.get('raw_words',0),changed_raw_keys=z.get('changed_raw_keys',0),old_needles=x.get('needles','')+'+'+y.get('needles',''),new_needles=z.get('needles','-'),alias=z.get('alias',0),quads=z.get('quads','-'),keys=z.get('keys',0),barrier=z.get('barrier',0))
    for prefix,c in [('old',old),('new',new)]:
        for k,v in c.items():
            if k!='n':row[prefix+'_'+k]=v/c['n']
        row[prefix+'_density']=1000*c['mask_hit' if prefix=='old' else 'joined_hit']/c['bytes']
    rows.append(row)
with (root/'summary.tsv').open('w') as f:
    w=csv.DictWriter(f,delimiter='\t',fieldnames=rows[0].keys())
    w.writeheader()
    for r in rows:w.writerow({k:round(v,4) if type(v)==float else v for k,v in r.items()})
for fam in ('small','moderate','distributed','popular'):
    print('\nfixture CPU prior masks routes bytes(kB) remapped_keys alias changes(%) mask-hit combined-hit accepted unique results per doc')
    for r in rows:
        if r['family']==fam:
            print(f"{r['case']:23} {r['cpu']:+5.1f} {r['prior_cpu']:+5.1f} {r['old_masks']} {r['old_route']}/{r['new_route']} {(r['old_bytes']/1000):4.1f}/{(r['new_bytes']/1000):4.1f} {r['changed_raw_keys']} {r['alias']} {100*r['new_changed']:3.0f} {r['old_mask_hit']:5.1f} {r['new_joined_hit']:5.1f} {r['new_accepted']:5.1f} {r['new_unique']:4.1f} {r['new_ids']:4.1f}")
