from pathlib import Path
import sys,random
base=Path(sys.argv[1]);dest=Path(sys.argv[2]);out=dest/'separate/data/external';out.mkdir(exist_ok=True,parents=True)
for f in (base/'external').iterdir():
    if f.name=='index.tsv':
        (out/f.name).write_text(f.read_text().replace('\tmixed\t','\texpression\t'))
    elif not (out/f.name).exists():
        (out/f.name).hardlink_to(f)
for src,p in [('cooccur','separate'),('cooccur-guard','separate-check')]:
    rows=(dest/f'plans/{src}.txt').read_text().splitlines()
    random.Random(75174).shuffle(rows)
    (dest/f'plans/{p}.txt').write_text('\n'.join(rows)+'\n')
