"""Stratify the same shuffled short-text comparison across CPU assignments."""
from pathlib import Path
from random import Random
import sys,shutil
root=Path(sys.argv[1])
dst=root/'blend/data/external'
dst.mkdir(exist_ok=True,parents=True)
cases={}
index={}
for name,src in zip("rules-eval fresh-eval confirm-eval hold-eval natural-other natural-cjk novel-s novel-hold-s".split(),sys.argv[2:],strict=True):
    src=Path(src)/'external'
    meta={row.split()[0]:row for row in (src/'index.tsv').read_text().splitlines()}
    for item in (root/'plans'/f'{name}-short.txt').read_text().splitlines():
        case=item.split('/')[1]
        if case in index:continue
        index[case]=meta[case]
        cases[case]=name
        for ext in ['.docs','.rules']:shutil.copyfile(src/(case+ext),dst/(case+ext))
(dst/'index.tsv').write_text(''.join(index[k]+'\n' for k in sorted(index)))
(root/'blend/panels.tsv').write_text(''.join(k+'\t'+cases[k]+'\n' for k in sorted(index)))
for api in ['find','match_ids_into','find_all_into','is_match']:
    ids=[f'external/{k}/{api}' for k in sorted(index)]
    Random(82181+len(ids)*len(api)).shuffle(ids)
    (root/'plans'/('blend-'+api+'.txt')).write_text('\n'.join(ids)+'\n')
print(len(index),'dictionaries')
