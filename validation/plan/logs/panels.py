from pathlib import Path
import random
from collections import Counter
s=Path('/workspace/scratch'); M=s/'rethink/mine'; D=s/'continuum/plan'
random.seed(4194)
def save(key,grid):
    random.shuffle(grid)
    (D/f'plans/{key}.txt').write_text('\n'.join(grid)+'\n')
    print(f'{key}: {len(grid)}')
def cells(names,apis='find find_all_into'):
    return [f'{name}/{api}' for name in names for api in apis.split()]
def pick(name,*families,lang='de|en|fr'):
    return [f'external/{key}' for key,family,*_ in [l.split() for l in (name/'external/index.tsv').read_text().splitlines()] if key[:2] in lang and (family in families or not families)]
# Mirror the same rules in a single raw view to separate evidence from folding and offsets.
src=s/'horizon/scope-log/ordinary/external'
out=D/'solo/external'
out.mkdir(exist_ok=True,parents=True)
for f in src.iterdir():
    if f.name=='index.tsv':
        (out/f.name).write_bytes(f.read_bytes().replace(b'\tmixed\t',b'\texpression\t'))
    else:
        (out/f.name).write_bytes(f.read_bytes())
for sample,langs in [('s','de|en|fr'),('q','es|it|nl')]:
    names=pick(D/'solo',lang=langs)
    for k in ('solo','rules'):
        save(k+'-'+sample,cells(names))
        save(k+'-id-'+sample,cells(names, 'is_match match_ids_into'))
for k,langs in [('fresh','en|de|es'),('confirm','fr|it|nl'),('hold','sv|ro|pt')]:
    src=dict(fresh=s/'flow/data',confirm=s/'flow/confirm-log/work/data',hold=s/'horizon/hold/data')[k]
    names=pick(src,'expression','mixed',lang=langs)
    save(k+'-s',cells(names))
    save(k+'-id-s',cells(names,'is_match match_ids_into'))
for k in ('core-eval','natural-cjk','natural-other'):
    names=sorted({cell.rsplit('/',1)[0] for cell in (M/f'plans/{k}.txt').read_text().splitlines()})
    if k=='core-eval':
        names=[name for name in names if any(v in name for v in ('compound','mixed-rules','local-evidence','shared-views','reduced-views','late-condition','covered'))]
    else: names=[name for name in names if 'head' in name]
    save(k+'-s',cells(names))
    save(k+'-id-s',cells(names,'is_match match_ids_into'))
