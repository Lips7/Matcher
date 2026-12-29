"""Positive counterexamples for overconservative fallback. Run after structural.py."""
from pathlib import Path
import sys, random
r=random.Random(58475)
root=Path(sys.argv[1])/'external'
labels=[]
for line in (root/'index.tsv').read_text().splitlines():
    key,_,rows,n=line.split('\t')
    if '-miss' not in key:continue
    rules=(root/(key+'.rules')).read_text().splitlines()
    docs=(root/(key+'.docs')).read_text().splitlines()
    x,y=rules[3].split('&')
    vs=[a.split('~')[0] for a in rules if '~' in a][1::2]
    for kind,head,tail in [('sole',x,y),('local',x+' '+y,''),('permitted',' '.join(vs[:4]),''),('overlap',' '.join(rule.split('{')[0] for rule in rules if '{' in rule)[:56],'')]:
        name=key.replace('-miss','-'+kind)
        (root/(name+'.rules')).write_text('\n'.join(rules)+'\n')
        (root/(name+'.docs')).write_text('\n'.join(f'{head} {doc} {tail}' for doc in docs)+'\n')
        labels.append(f'{name}\tmixed\t{rows}\t{n}')
with (root/'index.tsv').open('a') as target:
    print(*labels,sep='\n',file=target)
plans=['external/'+line.split('\t')[0]+'/find' for line in labels]
r.shuffle(plans)
print('\n'.join(plans))
