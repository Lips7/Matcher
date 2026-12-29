from pathlib import Path
from random import Random
src=Path('plans/cooccur.txt').read_text().splitlines()
for mode,apis in [('bool',['is_match']),('list',['find_all_into','match_ids_into']),('batch',['batch_is_match','batch_find_all','batch_match_ids'])]:
    rows=[r.removesuffix('find')+q for r in src if 'blended' not in r for q in apis]
    Random(274).shuffle(rows)
    Path(f'plans/cooccur-{mode}.txt').write_text('\n'.join(rows)+'\n')
