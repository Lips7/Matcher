from pathlib import Path
import random
v=Path(__file__).parent
apis=['is_match','find_any']
def write(n, l):
    with (v/(n+".txt")).open("w") as f: print(*l,sep='\n',file=f)
primary=[f"{family}/{case}/batch_{a}@batch,batch:{rows}" for family in ['varied','varied-holdout'] for case in ['ascii-literal-32','han-literal-32','ascii-literal-2048','mixed-literal-32'] for rows in [8,24] for a in apis]
primary+=[f"{family}/en-long-literal-128/batch_{a}@batch,batch:8" for family in ['corpus-dev','corpus-holdout'] for a in apis]
write('primary',primary)
quick=[i for i in primary if '/batch_is_match' in i and ('-32/' in i and 'mixed' not in i or '/en-' in i)]
quick+=[f'filter-held/random-24-499-{dist}-{rows}/batch_is_match' for rows in [8,24,64] for dist in ["natural","early","dense","near","scatter","mostly","prelude","alternating"]]
quick+=[f'filter-held/random-24-{length}-{dist}-8/batch_is_match' for length in [32,96,192] for dist in ['early','scatter','natural']]
write("quick",quick)
full=[f'filter-held/random-{n}-{length}-{mode}-{rows}/batch_is_match' for n in [12,24,72,512] for length,rows in [(499,8),(379,24),(192,16)] for mode in ['natural','early','dense','near','prelude','mostly','scatter','bursts','ragged','offset']]
write("risk",full)
