"""Broad mixed dictionaries with one shared or private frequent condition."""
from pathlib import Path
import random
base=Path(__file__).parent
dst=base/'data2'/'external'
dst.mkdir(exist_ok=True,parents=True)
rng=random.Random(93114)
index=[];screen=[]
for label,term in [('byte','a'),('word','shared')]:
    for design in ('guarded','unconditional','raw','scoped','cross','overlap','threshold','veto'):
        words=[''.join(rng.choice('bcdefgijklmnopqrstwxyz') for i in range(rng.randint(4,9))) for j in range(384)]
        rules=[]
        for i in range(192):
            left,right=words[i],words[192+i]
            if i<48:
                left=term
                kind=i%4
                if design=='raw' and i%2:
                    left='other'
                if design in ('guarded','raw','veto') or (design=='scoped' and i%2==0) or (design in ('cross','threshold') and kind in (0,3)):
                    left=rf'\b{left}\b'
                if design=='threshold':
                    left+='{2,}'
                if design=='overlap':
                    left=term*(i//16+1)
                    if kind in (0,3):left=rf'\b{left}\b'
            elif i%5 in (0,1):
                left=rf'\b{left}\b'
            sep='~' if design=='veto' or i%4>=2 else '&'
            rules.append(left+sep+right)
        for shape,unit in [('dense',term+' '),('caps',term.upper()+' '),('expand','Ａ ' if term=='a' else 'ｓｈａｒｅｄ '),('overlap',term)]:
            docs=[(unit*4096).encode()[:4096].decode(errors='ignore')+tail for tail in ('',words[193],words[192],words[208])]
            name=f'{label}-{design}-{shape}'
            (dst/f'{name}.docs').write_text('\n'.join(docs)+'\n')
            (dst/f'{name}.rules').write_text('\n'.join(rules)+'\n')
            index.append(f'{name}\tmixed\t{len(docs)}\t{len(rules)}\n')
            for api in ('find','is_match','match_ids_into'):
                screen.append(f'external/{name}/{api}\n')
rng.shuffle(screen)
(dst/'index.tsv').write_text(''.join(index))
(base/'hazard2.txt').write_text(''.join(screen))
