import csv, sys, statistics as s
from pathlib import Path
base=Path(__file__).parent
rows=[]
for name in ['proj','tail','step','drain','drain-others','min','drain2','shadow','finish','drain-risks','finish-risks','drain-multi']:
    if not (base/(name+'.tsv')).exists(): continue
    with (base/(name+'.tsv')).open() as f: data=list(csv.DictReader(f, delimiter='\t'))
    for suite in sorted(set(row['cell'].split('/')[0] for row in data)):
        vals={row['cell']:float(row['CPU/unit'][:-1]) for row in data if row['cell'].split('/')[0]==suite}
        worst=max(vals,key=vals.get)
        rows.append((name,suite,len(vals),sum(v<0 for v in vals.values()),sum(v>5 for v in vals.values()),round((s.geometric_mean(1+v/100 for v in vals.values())-1)*100,2),round(s.median(vals.values()),2),vals[worst],worst))
w=csv.writer(sys.stdout,delimiter='\t',lineterminator='\n')
w.writerow(('experiment','suite','cells','lower_CPU','above_5pct','geo_pct','median_pct','worst_pct','worst'))
w.writerows(rows)
