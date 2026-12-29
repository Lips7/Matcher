from pathlib import Path
from urllib.request import urlopen
from hashlib import sha256
src=Path('inputs');src.mkdir(exist_ok=True)
sets={'el_gdt':'Greek-GDT', 'ja_gsd':'Japanese-GSD','zh_gsdsimp':'Chinese-GSDSimp','ru_gsd':'Russian-GSD','he_htb':'Hebrew-HTB','ar_padt':'Arabic-PADT','hi_hdtb':'Hindi-HDTB','ko_gsd':'Korean-GSD'}
for name,project in sets.items():
 for split in ['train','test']:
  f=src/f'{name}-ud-{split}.conllu'
  u=f'https://raw.githubusercontent.com/UniversalDependencies/UD_{project}/r2.16/{f.name}'
  if not f.is_file():
   try:
    with urlopen(u,timeout=30) as r:
     f.write_bytes(r.read())
   except Exception as e: print('failed',name,str(e),flush=True);break
  print(sha256(f.read_bytes()).hexdigest(),f,flush=True)
