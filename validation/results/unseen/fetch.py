from pathlib import Path
from urllib.request import urlopen
import hashlib,sys
root=Path(__file__).resolve().parent
inputs=root/'inputs';inputs.mkdir(exist_ok=True)
ref=root/'inputs.sha256'
sources=[('da_ddt','Danish-DDT'), ('id_gsd','Indonesian-GSD'),('tr_imst','Turkish-IMST'),('cs_cac','Czech-CAC')]
checks=[]
for code,repo in sources:
 for split in ['train','test']:
  dest=inputs/f'{code}-ud-{split}.conllu'
  if not dest.exists():
   try:
    with urlopen(f'https://raw.githubusercontent.com/UniversalDependencies/UD_{repo}/r2.16/{dest.name}', timeout=45) as r: contents=r.read()
    assert b'# text = ' in contents
    dest.write_bytes(contents)
   except Exception as e:
    print(code,split,e);continue
  contents=dest.read_bytes()
  print(code,split,len(contents))
  checks.append(hashlib.sha256(contents).hexdigest()+'  '+dest.name+'\n')
if ref.exists():assert ref.read_text()==''.join(checks)
else:ref.write_text(''.join(checks))
