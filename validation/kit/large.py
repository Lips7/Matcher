"""Medium paragraphs and longer documents, separate from short-text controls."""
from pathlib import Path
from random import Random
import sys,shutil
root=Path(sys.argv[1])
dst=root/'large/data/external'
dst.mkdir(exist_ok=True,parents=True)
index={}
for folder in sys.argv[2:]:
    src=Path(folder)/'external'
    for line in (src/'index.tsv').read_text().splitlines():
        case,family,_,n=line.split()
        if family!='mixed' or int(n)<100 or '-short-' in case:continue
        if not case.endswith(('128','512','2048')): continue
        assert case not in index
        index[case]=line
        for ext in ['.docs','.rules']:shutil.copyfile(src/(case+ext),dst/(case+ext))
(dst/'index.tsv').write_text(''.join(index[k]+'\n' for k in sorted(index)))
(root/'plans').mkdir(exist_ok=True,parents=True)
for api,name in [('match_ids_into','ids'),('batch_match_ids','batch'),('is_match','bool'),('find','find'),('find_all_into','all')]:
    ids=[f'external/{k}/{api}' for k in sorted(index)]
    Random(92041+len(ids)*len(api)).shuffle(ids)
    (root/'plans'/('large-'+name+'.txt')).write_text('\n'.join(ids)+'\n')
print(len(index),'dictionaries')
