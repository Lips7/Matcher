from pathlib import Path
import statistics, csv
root=Path(__file__).parent
tables=[]
for label in ('matched','isolated'):
    cells={}
    with (root/f'bitmap-{label}.tsv').open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            assert row['cpu']=='0' and row['units_per_pass']=='256'
            samples=cells.setdefault(row['cell'],{})
            pair=samples.setdefault(int(row['block']),[0,0])
            pair[int(row['side'])]+=int(row['cpu_ns'])
    ratios={k:statistics.median(b/a for a,b in v.values()) for k,v in cells.items()}
    print(label,len(cells),sum(x<1 for x in ratios.values()),f'geomean {statistics.geometric_mean(ratios.values())-1:+.2%}, median {statistics.median(ratios.values())-1:+.2%}')
    tables.append(ratios)
for name in dict.fromkeys(k.split('/')[0] for k in tables[0]):
    print(f'{name:22s}', '  '.join(' '.join(f'{t.get(name+"/"+api,1)-1:+7.2%}' for api in ('batch_match_ids','batch_find_all')) for t in tables))
