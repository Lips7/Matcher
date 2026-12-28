from pathlib import Path
import random
p=Path(__file__).parent
cases = ['corpus-'+t+'/en-long-literal-128' for t in ['dev','holdout']] + ['varied'+t+'/ascii-literal-32' for t in ['','-holdout']]
cases.extend('external/'+w.split()[0] for w in (p/'data/external/index.tsv').read_text().splitlines() if not w.startswith('syn') and w.split()[1]=='literal' and int(w.split()[3])<=192)
random.seed(70123)
for label,api in [('targets',['is_match','find_any']),('broad',['find','match_ids_into','find_all_into']),('batch',['batch_is_match','batch_find_any','batch_match_ids','batch_find']),('cost',['build'])]:
    cells = [c+'/'+a+'\n' for c in cases for a in api if (label!='batch' or '-short-' not in c) and (label!='cost' or '-long-' in c)]
    random.shuffle(cells)
    (p/label).write_text(''.join(cells))
