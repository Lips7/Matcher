from pathlib import Path
import random
d=Path(__file__).parent
f=Path('/workspace/scratch/flow')
def write(name,rows):
    random.Random(211).shuffle(rows)
    (d/f'{name}.txt').write_text(''.join(r+'\n' for r in rows))
apis='is_match find_any find match_ids match_ids_into find_all find_all_into'.split()
for idx,langs in enumerate([['de','es','en'],['fr','nl','it']]):
    def group(length,subset=apis):
        return [f'external/{lang}-{length}-{fam}/{api}' for lang in langs for fam in ('frequent','infrequent','midrank') for api in subset]
    write(f'ud{idx+1}',group('short'))
    write(f'ud{idx+1}ext',group('medium')+group('long'))
    write(f'ud{idx+1}batch',group('short',['batch_is_match','batch_find','batch_match_ids','batch_find_any','batch_find_all']))
write('probe',[f'external/{lang}-short-{fam}/{api}' for lang in ['de','es','en'] for fam in ('frequent','infrequent','midrank') for api in ['is_match','find','find_all_into']])
