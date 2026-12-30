from pathlib import Path
from itertools import product
import random
root=Path(__file__).resolve().parent
for language in ['de','fr','es']:
    cells=[f'external/x{language}-{width}-{rate}{q}128/{api}' for width,rate,q,api in product(('short','medium'),('main','rare'),('Single','Compound'),('is_match','batch_is_match'))]
    random.Random(16048).shuffle(cells)
    (root/'plans'/f'cross-{language}.txt').write_text(''.join(f'{k}\n' for k in cells))
