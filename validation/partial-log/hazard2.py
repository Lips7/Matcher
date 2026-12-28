"""Boundary, miss and collision stress on short documents."""
from pathlib import Path
import random
base=Path(__file__).parent
dst=base/'data2'/'external'
dst.mkdir(exist_ok=True,parents=True)
rng=random.Random(84623)
index=[];screen=[]
for count in [8,32,128]:
    words=['aaaab','bcdef','ubcdxyz','abcd','🦀zz','rrrr','iiii','ssss']
    while len(words)<count:
        w=''.join(rng.choice('abcdefgijklmnpqrstuvwxyz') for i in range(rng.randint(5,9)))
        if w not in words: words.append(w)
    words.sort()
    for tag,sizes in [('tiny',range(10,24)),('mid',range(24,48)),('edge',range(48,70)),('wide',range(70,132))]:
        for shape in ['early','late','sparse','dense','near','mixed']:
            docs=[]
            for i in range(96):
                n=rng.choice(sizes)
                w=words[i%count]
                unit={'near':'aaaa_', 'dense':'abcd', 'mixed':'🦀abcd..界'}.get(shape)
                if unit:s=(unit*n).encode()[:n].decode(errors='ignore')
                else:
                    hit=w if shape!='sparse' else ''
                    filler=''.join(rng.choice('abdegijmnpqrsxyz !') for i in range(n-len(hit.encode())))
                    s=hit+filler if shape=='early' else filler+hit
                docs.append(s)
            name=f'w{count}-{tag}-{shape}'
            (dst/f'{name}.docs').write_text('\n'.join(docs)+'\n')
            (dst/f'{name}.rules').write_text('\n'.join(words)+'\n')
            index.append(f'{name}\tliteral\t{len(docs)}\t{count}\n')
            for api in ('find','is_match','find_all_into'):
                screen.append(f'external/{name}/{api}\n')
rng.shuffle(screen)
(dst/'index.tsv').write_text(''.join(index))
(base/'hazard2.txt').write_text(''.join(screen))
