"""Distinct long mixes, including sparse misses and strong counterexamples."""
from pathlib import Path
import sys, random
r=random.Random(55091)
root=Path(sys.argv[1])/'external'
root.mkdir(exist_ok=True,parents=True)
names=[]
for script,alphabet,width in [('narrow','abcdefghijklmnopqrstuvwxyz',7),('wide',''.join(chr(i) for i in range(0x4e00,0x5000)),3)]:
    for n in (64,512):
        keys=[]
        while len(keys)<2*n:
            w=''.join(r.choices(alphabet,k=width))
            if w not in keys: keys.append(w)
        a,b=keys[:n],keys[n:]
        rules=[(rf'\b{x}\b', x+'&'+y, x+'~'+y,x+'{2,}')[(i%8)//2] for i,(x,y) in enumerate(zip(a,b))]
        for length in (4096,32768):
            rows=[]
            for doc in range(12):
                size=(length//(len(alphabet[0].encode())*width+1))+3
                rows.append(' '.join(''.join(r.choices(alphabet,k=width)) for _ in range(size)))
            negative=[5,13,21,29]
            for kind,head,tail in [
                ('miss','', ''),('late','',a[0]),
                ('guard',a[0], ''),('missing',a[3],''),
                ('blocked',' '.join(a[i] for i in negative),' '.join(b[i] for i in negative)),
                ('compete',a[3]+' '+a[1],b[3]),('repeat',a[7],a[7]),
                ('veto',a[5]+' '+a[6],b[5]+' '+a[6]),
            ]:
                name=f'{script}-{length}-{kind}{n}'
                docs=[f'{head} {row} {tail}' for row in rows]
                (root/f'{name}.rules').write_text('\n'.join(rules)+'\n')
                (root/f'{name}.docs').write_text('\n'.join(docs)+'\n')
                names.append(f'{name}\tmixed\t{len(docs)}\t{n}')
(root/'index.tsv').write_text('\n'.join(names)+'\n')
plans=['external/'+line.split('\t')[0]+'/find' for line in names]
r.shuffle(plans)
print('\n'.join(plans))
