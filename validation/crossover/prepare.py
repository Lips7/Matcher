"""Two switches on the same compiled code, inactive families and input lengths as negative controls."""
import csv,random
from pathlib import Path
root=Path(__file__).resolve().parent
groups={}
for r in csv.DictReader((root/'weights.tsv').open(),delimiter='\t'):
    if not r['panel'].startswith('natural-'):continue
    key=r['cell']
    _,name,api=key.split('/')
    lang,width,terms=name.split('-')
    if lang not in {'ar','he','hi','ja','zh','ko'}:continue
    if api not in ('find_all_into','match_ids_into','batch_find_all','batch_match_ids'):continue
    groups.setdefault(lang,[]).append(key)
assert len(groups)==6
for lang,cells in sorted(groups.items()):
    assert len(cells)==72
    cells.sort()
    random.Random(1717).shuffle(cells)
    (root/'plans'/(lang+'.txt')).write_text(''.join(c+'\n' for c in cells))
