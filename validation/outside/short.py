"""Post-evaluation sensitivity check. Requires the prepared external data."""
from itertools import product
from pathlib import Path
from random import Random

root = Path(__file__).parent
folder = root/'data'/'external'
cases = []
rules = 'abcdefghijklmnopqrstuvwxyz'
for size, n, hit in product((12, 40, 96, 512, 2048), (13, 64, 256), (0, 10, 75)):
    rng = Random(20261228 + size)
    words = set()
    while len(words) < size:
        words.add(''.join(rng.choices(rules, k=rng.randint(5, 11))))
    words = sorted(words)
    rng = Random(9017 + n)
    docs = []
    for i in range(n):
        doc = ''.join(rng.choices(rules+'    ', k=rng.randint(12, 110)))
        if rng.randrange(100) < hit:
            word = rng.choice(words)
            j = rng.randrange(len(doc) - len(word) + 1)
            doc = doc[:j]+word+doc[j+len(word):]
        docs.append(doc)
    name = f'probe-{size}-{n}-{hit}'
    cases.append(name)
    (folder/(name+'.rules')).write_text('\n'.join(words)+'\n')
    (folder/(name+'.docs')).write_text('\n'.join(docs)+'\n')

index = folder/'index.tsv'
entries = [s for s in index.read_text().splitlines() if not s.startswith('probe-')]
for name in cases:
    _,size,n,_hit = name.split('-')
    entries.append(f'{name}\tliteral\t{n}\t{size}')
index.write_text('\n'.join(entries)+'\n')
selectors = [f'external/{name}/batch_{api}' for name in cases for api in ('is_match','find_any')]
Random(7893).shuffle(selectors)
print('\n'.join(selectors))
