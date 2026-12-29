"""Prepare optional equal-state branch controls outside any checkout. Does not run the matcher."""
from pathlib import Path
from random import Random
from sys import argv
from unicodedata import category

import os
source = Path(os.getenv('UNSEEN_DATA', '/workspace/scratch/continuum/main/unseen/data'))/'external'
target = Path(argv[1]) if len(argv) == 2 else None
index, plans = [], []
if target:
    external = target/'external'
    external.mkdir(parents=True, exist_ok=False)

for lang in ('bg', 'ta'):
    for rank in ('rank0n192','rank512n1024'):
        rules = (source/f'{lang}-short-{rank}.rules').read_text()
        words = rules.splitlines()
        assert min(map(len, words)) >= 2
        starters = sorted({w[0] for w in words})
        alpha = set(''.join(words))
        inert = sorted(alpha.difference(starters))
        size = len(starters[0].encode())
        assert all(len(c.encode()) == size for c in alpha)
        leads = {c.encode()[0] for c in starters}
        # Same script block as the dictionary, same UTF-8 lead family.
        block = ord(starters[0]) // 128 * 128
        blanks = [chr(i) for i in range(block, block+128)
                  if chr(i) not in alpha and category(chr(i))[0] in 'LM'
                  and chr(i).encode()[0] in leads]
        assert blanks
        bigrams = {w[:2] for w in words}
        failed = [(x,y) for x in starters for y in inert if x+y not in bigrams]
        assert failed
        for mode in ('live','root'):
            docs = {name: [] for name in ('known','rare','half','cluster','absent')}
            rng = Random(971)
            for row in range(96):
                chunks = []
                for _ in range(32 if mode == 'live' else 64):
                    # After x, both y and z take the DFA to row 0 with no report.
                    x,y = rng.choice(failed) if mode == 'live' else ('',rng.choice(inert))
                    z = rng.choice(blanks)
                    chunks.append((x+y,x+z))
                order = list(range(len(chunks)))
                rng.shuffle(order)
                end = words[row] if row % 2 else ''
                for key, out in docs.items():
                    count = {'known':0, 'rare':len(order)//4, 'half':len(order)//2,
                             'cluster':len(order)//2, 'absent':len(order)}[key]
                    mask = set(range(count)) if key == 'cluster' else set(order[:count])
                    text = ''.join(pair[i in mask] for i,pair in enumerate(chunks)) + end
                    assert len(text.encode()) < 256
                    out.append(text)
            for key, texts in docs.items():
                label = f'{lang}-{mode}-{key}-{rank}'
                index.append(f'{label}\tliteral\t{len(texts)}\t{len(words)}')
                for api in ('is_match','find','match_ids_into','find_all_into'):
                    plans.append(f'external/{label}/{api}')
                if target:
                    (external/f'{label}.rules').write_text(rules)
                    (external/f'{label}.docs').write_text('\n'.join(texts)+'\n')
if target:
    (external/'index.tsv').write_text('\n'.join(index)+'\n')
    Random(895).shuffle(plans)
    (target/'cases.txt').write_text('\n'.join(plans)+'\n')
print(len(index), 'fixtures',len(plans),'API cases',target or 'dry run')
