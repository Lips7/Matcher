from pathlib import Path
from urllib.request import urlopen
from hashlib import sha256
import csv
here=Path(__file__).resolve().parent
trees={'et':'Estonian-EDT','fi':'Finnish-TDT','pl':'Polish-PDB','sr':'Serbian-SET','tr':'Turkish-IMST'}
pin=here/'sources.tsv'
hashes=dict(csv.reader(pin.open(),delimiter='\t')) if pin.exists() else {}
for key,tree in trees.items():
    name=key+'_'+tree.split('-')[1].lower()+'-ud-dev.conllu'
    path=here/'inputs'/name
    if not path.exists():
        url=f'https://raw.githubusercontent.com/UniversalDependencies/UD_{tree}/r2.16/{name}'
        with urlopen(url,timeout=60) as reply:data=reply.read()
        assert b'# text = ' in data and b'\t' in data
        path.write_bytes(data)
    digest=sha256(path.read_bytes()).hexdigest()
    assert not hashes or hashes[name]==digest
    print(name,digest,sep='\t',flush=True)
