from pathlib import Path
from random import Random
import sys
src=Path(sys.argv[1]);out=Path(sys.argv[2])
def write(p,cells):
    cells=list(dict.fromkeys(cells))
    Random(88354).shuffle(cells)
    if cells:
        (out/(p+'.txt')).write_text('\n'.join(cells)+'\n')
        print(p,len(cells))
for name in ['natural-other','natural-cjk','novel-s','novel-hold-s','rules-eval','hold-eval','fresh-eval','confirm-eval','language-s','unseen']:
    orig=(src/(name+'.txt')).read_text().splitlines()
    for tag,pattern in [('short','-short-'),('normal','-medium-')]:
        write(name+'-'+tag,[k for k in orig if pattern in k and 'batch_' not in k and not k.endswith('is_match')])
for panel in ['challenge-real','challenge-support','challenge-small','gaps','novel-shortproof']:
    orig=(src/(panel+'.txt')).read_text().splitlines()
    def single(k):
        m={'batch_find_all':'find_all_into','batch_match_ids':'match_ids_into','batch_find':'find'}
        h,api=k.rsplit('/',1)
        return h+'/'+m[api]
    write(panel+'-one',[single(k) for k in orig if k.endswith(('batch_find_all','batch_match_ids','batch_find'))])
    write(panel+'-rows',orig)
