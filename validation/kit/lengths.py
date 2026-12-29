"""Populate the gap between messages and paragraphs with length-bounded UD clauses."""
from pathlib import Path
import random,sys,shutil
src,out=map(Path,sys.argv[1:3])
base=src/'external'
data=out/'data'/'external'
data.mkdir(exist_ok=True,parents=True)
rows=[]
cells=[]
for lang in ['en','fr','sv']:
    for size in [24,512]:
        stem=f'{lang}-medium-case{size}'
        texts=(base/(stem+'.docs')).read_bytes().splitlines()
        for width in [96,128,160,192,224,256,320]:
            docs=[s[:width].decode('utf8',errors='ignore') for s in texts]
            case=f'{lang}-{width}-case{size}'
            rows.append(f'{case}\tmixed\t{len(texts)}\t{size}')
            shutil.copyfile(base/(stem+'.rules'),data/(case+'.rules'))
            (data/(case+'.docs')).write_text('\n'.join(docs)+'\n')
            cells.extend(f'external/{case}/{api}' for api in ['batch_match_ids','batch_find','batch_find_all'])
(data/'index.tsv').write_text('\n'.join(rows)+'\n')
random.Random(715).shuffle(cells)
(out/'lengths.txt').write_text('\n'.join(cells)+'\n')
