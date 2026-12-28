"""Compare high-repetition mixed dictionaries and private-anchor controls."""
from pathlib import Path
import random
base=Path(__file__).parent
dst=base/'data'/'external'
dst.mkdir(exist_ok=True,parents=True)
rng=random.Random(28511)
index=[];screen=[]
for label,term in [('byte','a'),('word','shared')]:
    for design in ('guards','unconditional','private','delay','divergent','threshold','anchor','direct'):
        for scope in ('both','raw'):
            if scope=='raw' and design not in ('unconditional','private','divergent','anchor'):continue
            n=48
            rules=[r'\blatent\b~disabled', r'\blatent\b~disabled']
            if design=='anchor':rules[0]='latent~disabled'
            for i in range(n):
                t=term if scope=='both' or i%2==0 else 'other'
                private=f'rare{i:03d}'
                selected={
                    'guards':rf'\b{t}\b&{private}',
                    'unconditional':f'{t}&{private}',
                    'private':rf'{t}&\b{private}\b',
                    'delay':rf'\b{t}\b~{private}',
                    'divergent':f'{t}|{private}~deny',
                    'threshold':f'{t}{{2,}}&{private}',
                    'anchor':f'{t}&{private}',
                    'direct':t if i>=4 else rf'\b{t}\b&{private}',
                }[design]
                rules.append(selected)
            for shape,unit in [('dense',term+' '),('caps',term.upper()+' '),('expand','Ａ ' if term=='a' else 'ｓｈａｒｅｄ ')]:
                docs=[(unit*4096).encode()[:4096].decode(errors='ignore')+tail for tail in ('','rare001','deny','rare030')]
                name=f'{label}-{design}-{scope}-{shape}'
                (dst/f'{name}.docs').write_text('\n'.join(docs)+'\n')
                (dst/f'{name}.rules').write_text('\n'.join(rules)+'\n')
                index.append(f'{name}\tmixed\t{len(docs)}\t{len(rules)}\n')
                for api in ('find','is_match','match_ids_into'):
                    screen.append(f'external/{name}/{api}\n')
rng.shuffle(screen)
(dst/'index.tsv').write_text(''.join(index))
(base/'hazard.txt').write_text(''.join(screen))
