from pathlib import Path
from random import Random
from sys import argv
r=Random(929771)
root=Path(argv[1])/'external'
root.mkdir(exist_ok=True,parents=True)
plans=[]
cases=[]
for span in [512,4096,65536]:
 for mode in ['single','cluster','early','tail','none','even','full']:
    rules=['ab']+['a'+''.join(r.choices('bcdefghijkl',k=6)) for i in range(45)]
    docs=[]
    for j in range(24):
        n=span+j
        t=list('x'*n)
        marks={'single':[0],'cluster':[0,2,4],'early':[0],'none':[],'tail':[],'even':[],'full':[]}[mode]
        for i in range(4):
            for k in marks:t[i*(n//4)+k]='a'
        if mode=='even':t[::11]='a'*len(t[::11])
        if mode=='full':t[::3]='a'*len(t[::3])
        if mode=='early':t[:2]='ab'
        if mode=='tail' or j%2:t[-2:]='ab'
        docs.append(''.join(t))
    key=f'place-{span}-{mode}'
    cases.append(f'{key}\tliteral\t24\t46\n')
    for ext,lines in [('docs',docs),('rules',rules)]: (root/f'{key}.{ext}').write_text(''.join(x+'\n' for x in lines))
    for q in ['is_match','find','match_ids_into','find_all_into']:
        plans.append(f'external/{key}/{q}\n')
(root/'index.tsv').write_text(''.join(cases))
r.shuffle(plans)
print(''.join(plans),end='')
