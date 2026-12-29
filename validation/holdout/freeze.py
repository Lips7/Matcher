import csv,hashlib,random
from pathlib import Path
root=Path(__file__).resolve().parent
source=root.parent/'more-prose'
assert not (root/'preregistered').exists()
expected={}
for r in csv.DictReader((source/'expected.tsv').open(),delimiter='\t'):
    fixture,method=r['cell'].rsplit('/',1)
    if method not in ('is_match','batch_is_match'): continue
    brand,lang,width,kind,size=fixture.split('/')[-1].split('-')
    assert brand=='more' and size in ('r24','r128','r512')
    assert lang in ('fr','de','es') and width in ('short','medium','long')
    if width=="long": continue
    expected.setdefault('more-'+lang,[]).append(r['cell'])
assert {len(v) for v in expected.values()}=={24} and len(expected)==3
for name,cells in expected.items():
    assert len(cells)==len(set(cells))
    order=sorted(cells,key=lambda k:hashlib.sha256(('prose14/'+k).encode()).digest())
    (root/'plans'/(name+'.txt')).write_text(''.join(k+'\n' for k in order))
for file in ('expected.tsv','generated.sha256'):
    (root/file).write_bytes((source/file).read_bytes())
