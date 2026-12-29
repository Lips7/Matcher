from pathlib import Path
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import sys
projects={'el_gdt':'Greek-GDT','ru_gsd':'Russian-GSD','ar_padt':'Arabic-PADT','he_htb':'Hebrew-HTB','fa_seraji':'Persian-Seraji','bg_btb':'Bulgarian-BTB','hy_armtdp':'Armenian-ArmTDP','uk_iu':'Ukrainian-IU','ur_udtb':'Urdu-UDTB'}
def fetch(name):
    d=Path('inputs')
    d.mkdir(exist_ok=True)
    lines=[]
    for group in ['train','dev']:
        f=d/f'{name}-ud-{group}.conllu'
        source=next((Path(x)/f.name for x in sys.argv[1:] if (Path(x)/f.name).exists()),None)
        if source:
            f.write_bytes(source.read_bytes())
        if not f.is_file():
            for i in range(3):
                try:
                    u=f'https://raw.githubusercontent.com/UniversalDependencies/UD_{projects[name]}/r2.16/{f.name}'
                    with urllib.request.urlopen(u,timeout=25) as r:body=r.read()
                    assert b'# text = ' in body
                    f.write_bytes(body)
                    break
                except Exception:
                    if i==2:raise
        lines.append(sha256(f.read_bytes()).hexdigest()+'  '+str(f))
    return '\n'.join(lines)
with ThreadPoolExecutor(4) as pool:
    for pair in pool.map(fetch,projects):
        print(pair,flush=True)
