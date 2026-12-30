"""Check held windows against pinned source intervals and original dictionaries."""
import csv,hashlib,sys
from pathlib import Path
base=Path(__file__).resolve().parent.parent
def rows(path):
    with path.open() as f:return list(csv.DictReader(f,delimiter='\t'))
def sha(b):return hashlib.sha256(b).hexdigest()
new=base/'more-prose'
old=base.parent/'eleventh/books/fixed'
vocab=base.parent/'twelfth/vocabulary/prepared'
if len(sys.argv)>1:
    new,old,vocab=map(Path,sys.argv[1:])
pairs={'training_sha256':'train_sha256','reserved_sha256':'doc_partition_sha256',
       'reserved_stream_sha256':'doc_stream_sha256','normalization_sha256':'map_sha256'}
sources={r['panel']:r for r in rows(old/'source-audit.tsv')}
prior=rows(old/'fragments.tsv')
fresh=rows(new/'fragments.tsv')
ref=rows(new/'reference.tsv')
seen=set()
for meta in rows(new/'source-audit.tsv'):
    p=meta['panel']
    assert p not in seen
    seen.add(p)
    assert all(meta[k]==sources[p][other] for k,other in pairs.items())
    intervals=[]
    for r in prior+fresh:
        if r['panel']!=p:continue
        start,end=int(r['start_byte']),int(r['end_byte'])
        assert start>=0 and end-start==int(r['bytes'])
        intervals.append((start,end,r['sha256']))
    intervals.sort()
    assert len(set(h for _,_,h in intervals))==len(intervals)
    assert all(a[1]<=b[0] for a,b in zip(intervals,intervals[1:]))
    for width in ('short','medium','long'):
        selected=[r for r in fresh if r['panel']==p and r['length']==width]
        if not selected:assert width=='long';continue
        expected=[r['sha256'] for r in sorted(selected,key=lambda r:int(r['ordinal']))]
        assert len(expected)==int(meta['new_'+width])
        cases=[r for r in ref if r['case'].startswith('external/more-'+p[6:]+'-'+width+'-')]
        assert len(cases)==6
        for case in cases:
            prefix=new/'data'/case['case']
            hashes=[sha(b) for b in prefix.with_suffix('.docs').read_bytes().rstrip(b'\n').split(b'\n')]
            assert hashes==expected
            root=vocab if '-rare-' in case['case'] else old
            assert prefix.with_suffix('.rules').read_bytes()==(root/'data'/case['source_dictionary']).with_suffix('.rules').read_bytes()
        print(p,width,len(expected),'nonoverlapping windows, six original dictionaries')
assert len(seen)==3
