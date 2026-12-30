"""Check exact oracle equivalence before splitting the pre-registered labels panel."""
from pathlib import Path
import csv
from collections import Counter
from summary import report
here=Path(__file__).resolve().parent
expected={r['cell']:(r['units_per_pass'],r['proof']) for r in csv.DictReader((here/'corrected.tsv').open(),delimiter='\t')}
assert len(expected)==288
for name in ('aa','full13','lean15'):
 counts=Counter()
 for file in sorted((here/'runs').glob('label-held-*-'+name+'.tsv')):
    for row in csv.DictReader(file.open(),delimiter='\t'):
        key=row['cell']
        assert expected[key]==(row['units_per_pass'],row['proof']),(name,key)
        counts[key]+=1
 assert counts.keys()==expected.keys() and set(counts.values())=={48}
 print(name,len(counts),'oracle proofs checked')
 if name=='aa':continue
 for width in ('short','medium','long'):
    for family in ('both','common','singleton'):
        for group in ('all','complete','find','witness'):
            def selected(k):
                _,case,api=k.split('/')
                if '-'+width+'-' not in case or (family!='both' and '-'+family+'-' not in case):
                    return False
                return {'all':True,'complete':'find_all' in api or 'match_ids' in api,'find':api.removeprefix('batch_')=='find',
                        'witness':api.endswith('is_match')}[group]
            report(width+' '+family+' '+group,'label-held-ar label-held-hi',name,select=selected)
