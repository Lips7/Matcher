import csv
from pathlib import Path
root=Path(__file__).resolve().parent
for group,fixture_count in [('books',216),('vocab',216),('held',200)]:
    expected={r['cell']:(r['units_per_pass'],r['proof']) for r in csv.DictReader((root/(group+'.tsv')).open(),delimiter='\t')}
    assert len(expected)==fixture_count
    for v in ('aa','suffix24','nominee24','warm24'):
        count={}
        for f in (root/'runs').glob(group+'-*-'+v+'.tsv'):
            for r in csv.DictReader(f.open(),delimiter='\t'):
                k=r['cell']
                assert expected[k]==(r['units_per_pass'],r['proof'])
                count[k]=count.get(k,0)+1
        assert count.keys()==expected.keys() and set(count.values())=={32}
        print(group,v,len(expected),'verified')
