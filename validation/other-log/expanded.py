from pathlib import Path
import random
root=Path(__file__).resolve().parent
def mk(name,fixtures,apis):
 cells=[f'{case}/{api}' for case in fixtures for api in apis.split()]
 random.Random(17490).shuffle(cells)
 with (root/f'{name}.txt').open('w') as out: print(*cells,sep='\n',file=out)
varied=[f'{suite}/{lang}-{fam}-{n}' for suite in ('varied-holdout',) for lang in ('ascii','mixed','han','cyrillic')for fam in ('compound','fold') for n in (32,2048)]
corpus=[f'corpus-holdout/{c}'for c in ['bank-normalize','en-long-normalize','en-long-normalize-1024','zh-short-normalize','zh-short-mixed']]
mk('extensions',varied+corpus,'is_match find match_ids_into find_all_into batch_is_match batch_find batch_match_ids batch_find_all')
