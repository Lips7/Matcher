from pathlib import Path
import csv,statistics as s,sys
base=Path(__file__).parent
w=csv.writer(sys.stdout,delimiter='\t',lineterminator='\n')
w.writerow(('experiment','group','cells','lower_CPU','above_5pct','geo_pct','median_pct','worst_pct','worst'))
for name in ['race','race2','race3']:
    if not (base/(name+'.tsv')).exists(): continue
    with (base/(name+'.tsv')).open() as f: data=list(csv.DictReader(f, delimiter='\t'))
    def group(cell):
        suite,case,_=cell.split('/')
        if suite=='batch':
            if 'early' in case or 'dense' in case: return 'dense/early'
            if 'boundary' in case or 'long-miss' in case: return 'boundary/miss'
            return 'batch-other'
        return suite
    for suite in sorted(set(group(row['cell']) for row in data)):
        vals={row['cell']:float(row['CPU/unit'][:-1]) for row in data if group(row['cell'])==suite}
        worst=max(vals,key=vals.get)
        w.writerow((name,suite,len(vals),sum(v<0 for v in vals.values()),sum(v>5 for v in vals.values()),round((s.geometric_mean(1+v/100 for v in vals.values())-1)*100,2),round(s.median(vals.values()),2),vals[worst],worst))
