"""Fetch only the ten versioned source files whose bytes were used to prepare the holdout."""
from pathlib import Path
from urllib.request import urlopen
from hashlib import sha256
import csv
root=Path(__file__).resolve().parent
dest=root/'inputs'
dest.mkdir(exist_ok=True)
trees={'et':'Estonian-EDT','fi':'Finnish-TDT','pl':'Polish-PDB','sr':'Serbian-SET','tr':'Turkish-IMST'}
with (root/'prepared/provenance.tsv').open() as f:
    for key,name,digest,_,split in csv.reader(f,delimiter='\t'):
        if Path(name).name!=name or not name.endswith('-ud-'+split+'.conllu'):raise ValueError('invalid name')
        path=dest/name
        url=f'https://raw.githubusercontent.com/UniversalDependencies/UD_{trees[key]}/r2.16/{name}'
        if path.exists():data=path.read_bytes()
        else:
            with urlopen(url,timeout=60) as reply:data=reply.read()
        if sha256(data).hexdigest()!=digest:raise ValueError('source changed: '+name)
        if not path.exists():
            with path.open('xb') as out:out.write(data)
        print(name,digest)
