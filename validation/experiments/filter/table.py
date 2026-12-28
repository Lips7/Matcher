from csv import DictReader
from pathlib import Path
from collections import defaultdict
import sys,statistics
folder=Path(__file__).parent
for name in sys.argv[1:]:
    rows=defaultdict(dict)
    for r in DictReader(open(folder/(name+'-summary.tsv')),delimiter='\t'):
        case,api=r['cell'].rsplit('/batch_',1)
        rows[case][api]=r
    print(name)
    for case,row in sorted(rows.items(),key=lambda p:(p[0].split('-')[0],int(p[0].split('-')[1]) if p[0].split('-')[1].isnumeric() else 0,int(p[0].split('-')[2]) if p[0].split('-')[2].isnumeric() else 0,p[0])):
        fields=[]
        for api in ['is_match','find','match_ids','find_all']:
            if api not in row: continue
            r=row[api]; pct=float(r['CPU/unit'][:-1]); ns=float(r['base_CPU_ns/unit'])
            fields.append(f"{pct:+5.0f}% {ns:5.0f}")
        print(f'{case:37s}', '  '.join(fields))
