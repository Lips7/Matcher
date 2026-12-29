from pathlib import Path
from urllib.request import urlopen
from hashlib import sha256
from concurrent.futures import ThreadPoolExecutor
src=Path('inputs');src.mkdir(exist_ok=True)
sets={'fa_seraji':'Persian-Seraji','bg_btb':'Bulgarian-BTB','hy_armtdp':'Armenian-ArmTDP','ta_ttb':'Tamil-TTB','ka_glc':'Georgian-GLC','mr_ufal':'Marathi-UFAL','uk_iu':'Ukrainian-IU','ur_udtb':'Urdu-UDTB'}
def get(t):
 name,split=t
 f=src/f'{name}-ud-{split}.conllu'
 url=f'https://raw.githubusercontent.com/UniversalDependencies/UD_{sets[name]}/r2.16/{f.name}'
 if not f.is_file():
  for trial in range(2):
   try:
    with urlopen(url,timeout=25) as r:body=r.read()
    assert b'# text = ' in body and b'\t' in body
    f.write_bytes(body)
    break
   except Exception as e:
    if trial==1:return 'failed '+name+' '+split+' '+str(e)
 return sha256(f.read_bytes()).hexdigest()+'  '+str(f)
with ThreadPoolExecutor(3) as pool:
 for line in pool.map(get,[(n,x) for n in sets for x in ['train','test']]):
  print(line,flush=True)
