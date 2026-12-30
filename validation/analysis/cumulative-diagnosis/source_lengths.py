"""Optional extraction of size metadata only, from previously frozen offline census."""
import csv,sys,hashlib,re
from pathlib import Path
from collections import defaultdict
here=Path(__file__).resolve().parent
p=Path(sys.argv[1]) if len(sys.argv)>1 else here.parents[1]/'thirteenth/coverage/documents.tsv'
groups=defaultdict(list)
with p.open() as f:
    for r in csv.DictReader(f,delimiter='\t'):
        if r['panel']=='probe' and re.fullmatch('[a-z]+-(short|medium|long)-case(24|128|512)',r['dataset']):
            assert int(r['doc'])==len(groups[r['dataset']])
            groups[r['dataset']].append((int(r['bytes']),r['doc_sha256']))
assert len(groups)==99
with (here/'lengths.tsv').open('w') as f:
    print('name','n','min','max','sum','le128','le512','docsHash',sep='\t',file=f)
    for name,docs in sorted(groups.items()):
        lengths=[length for length,h in docs]
        hashes=''.join(h for length,h in docs).encode()
        base=name.rsplit('case',1)[0]+'case24'
        assert docs==groups[base]
        print(name,len(docs),min(lengths),max(lengths),sum(lengths),*(sum(v<=lim for v in lengths) for lim in (128,512)),hashlib.sha256(hashes).hexdigest(),file=f,sep='\t')
print(p.name,hashlib.sha256(p.read_bytes()).hexdigest())
