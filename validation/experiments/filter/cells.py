import random
from pathlib import Path
def create(name, cases, apis=('is_match','find','match_ids','find_all')):
    rows=[f"{case if '/' in case else 'filter/'+case}/batch_{api}" for case in cases for api in apis]
    random.Random(842255).shuffle(rows)
    Path(__file__).with_name(name+'.txt').write_text('\n'.join(rows)+'\n')
create('shape',[f'random-{n}-{length}-{dist}' for n in [12,32,96] for length,dist in ([(128,'scatter'),(192,'natural'),(384,'natural'),(384,'early'),(384,'late'),(384,'dense'),(384,'repeat'),(384,'near'),(384,'false'),(384,'skew'),(2048,'scatter'),(8192,'natural')])]+['varied/ascii-literal-32','varied/ascii-literal-2048','varied/han-literal-32','varied/mixed-literal-32','bank-32-0-natural-256','english-32-256-natural','english-12-256-natural','english-96-768-natural','mixed-32-384-scatter','mixed-96-384-scatter'])
create('length',[f'random-{n}-{length}-{dist}' for n in [12,32,96] for length in [16,48,64,80,96,128,192,256,384,512,1536,4096] for dist in ['scatter','early']],('is_match','match_ids'))
create('adverse',[f'random-{n}-{length}-{dist}' for n in [12,32,96] for length,dist in [(384,x) for x in ['mostly','alternating','offset','cluster','bursts','prelude','ragged']]]+['varied/mixed-literal-2048','varied-holdout/mixed-literal-2048','varied-holdout/ascii-literal-32'])
create('short',[f'random-{n}-{length}-{dist}' for n in [12,32,96] for length,dist in [(16,'early'),(48,'scatter'),(64,'early'),(96,'scatter'),(192,'scatter'),(256,'scatter'),(384,'early'),(384,'mostly'),(512,'dense'),(512,'near')]]+['varied/ascii-literal-32','varied/han-literal-32','varied/mixed-literal-2048','varied-holdout/mixed-literal-2048','varied-holdout/ascii-literal-32'],('is_match','match_ids'))
create('varied',[f'{cs}/{s}-literal-{n}' for cs in ['varied','varied-holdout'] for s in ['ascii','mixed','han'] for n in [32,2048]])
create('independent',[f'filter-held/{lang}-{size}-{width}-{mode}' for lang in ['english','mixed','random'] for size in [8,24,48,128] for width,mode in [(283,'natural'),(739,'scatter')]]+['filter-held/bank-32-0-natural-256'])
create('risks',[f'filter-held/random-{n}-499-{mode}' for n in [24,72] for mode in ['early','dense','near','prelude','mostly','bursts']]+['varied/mixed-literal-2048','varied-holdout/mixed-literal-2048','varied/han-literal-32','varied/ascii-literal-2048','batch/ascii-balanced-512','batch/ascii-dense-32','batch/ascii-boundary-8','batch/split-early-32'])
create('tiny',[f'filter-held/random-{n}-499-{mode}-8' for n in [8,24,72] for mode in ['natural','early','dense','near','prelude','mostly','bursts']],('is_match','find','find_all'))
create('small',[f'filter-held/random-24-499-{mode}-{batch}' for mode in ['early','natural','dense'] for batch in [8,16,24,32,128]],('is_match','find','find_all'))
