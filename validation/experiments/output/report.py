import csv,sys,statistics
for path in sys.argv[1:]:
    vals=[]
    for r in csv.DictReader(open(path),delimiter='\t'):
        vals.append(float(r['CPU/unit'].rstrip('%')))
    if vals:
        print(path.split('/')[-1],len(vals),sum(v<0 for v in vals), f'geomean {(statistics.geometric_mean(1+v/100 for v in vals)-1)*100:.2f}%, median {statistics.median(vals):.2f}%, min {min(vals):.2f}, max {max(vals):.2f}')
