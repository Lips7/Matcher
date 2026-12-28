"""Use one learned English normalization dictionary on additional script panels."""
from pathlib import Path
import random,hashlib
root=Path(__file__).resolve().parent
h=root.parents[1]
f=h.parent/'flow'
d=root/'data'/'external'
d.mkdir(exist_ok=True,parents=True)
rules=(f/'data/external/en-short-norm.rules').read_bytes()
index=[]
checks=[]
cells=[]
for src in [f/'dense-inputs/external', h/'results/prefix/data/external']:
    for line in (src/'index.tsv').read_text().splitlines():
        name,kind,docs,n=line.split()
        lang,shape,family=name.split('-')
        if shape=='24':shape,family=family,shape
        if family not in ['24','top']:continue
        case=f'{lang}-{shape}-english'
        index.append(f'{case}\tnormalize\t{docs}\t{len(rules.splitlines())}')
        for ext,contents in [('rules',rules),('docs',(src/(name+'.docs')).read_bytes())]:
            (d/(case+'.'+ext)).write_bytes(contents)
            checks.append(hashlib.sha256(contents).hexdigest()+'  '+case+'.'+ext)
        for api in ['is_match','find','match_ids_into','find_all_into']:
            cells.append('external/'+case+'/'+api)
(d/'index.tsv').write_text('\n'.join(index)+'\n')
(root/'lang.sha256').write_text('\n'.join(checks)+'\n')
random.Random(125).shuffle(cells)
(h/'plans'/'lang-mapping.txt').write_text('\n'.join(cells)+'\n')
