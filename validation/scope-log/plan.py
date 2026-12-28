from pathlib import Path
import random
d=Path(__file__).parent
def write(name,rows):
    random.Random(381).shuffle(rows)
    (d/f'{name}.txt').write_text(''.join(r+'\n' for r in rows))
apis='is_match find_any find match_ids match_ids_into find_all find_all_into'.split()
for idx,langs in enumerate([['de','es','en'],['fr','nl','it']]):
    def group(subset=apis):
        return [f'external/{lang}-{length}-{fam}/{api}' for lang in langs for length in ('short','medium','long') for fam in ('mixed','mixed-small') for api in subset]
    write(f'ud{idx+1}',group())
    write(f'ud{idx+1}build',group(['build']))
    write(f'ud{idx+1}batch',group(['batch_is_match','batch_find','batch_match_ids','batch_find_any','batch_find_all']))
    if idx==0:write('probe',group(['is_match','find','find_all_into','match_ids_into']))
