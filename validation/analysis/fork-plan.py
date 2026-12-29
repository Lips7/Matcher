"""Instantiate a fresh comparison from the fixed 31-panel book, code and expression plans."""
from pathlib import Path
import hashlib, shutil, sys, subprocess
base=Path(__file__).resolve().parent.parent
key, gate,*variants=sys.argv[1:]
src=base/'twelfth/contracts'
out=base/key
out.mkdir(exist_ok=False)
for d in ['runs','results']:(out/d).mkdir()
shutil.copytree(src/'plans',out/'plans')
for p in [*src.glob('*.py'), *src.glob('*.tsv'), src/'go',src/'measure',src/'run']:
 s=p.read_text().replace('twelfth/contracts',key)
 if p.name=='go':
    index=s.index('cd "$base/'+key+'"')
    s='''#!/bin/bash
set -euo pipefail
base=/workspace/scratch/ongoing
until test -f "$base/'''+gate+'''-$1.done";do sleep 12;done
'''+s[index:]
    s=s[:s.index('for p in $panels;do')]+'''for v in '''+' '.join(variants)+''';do
 until grep -qs 'Finished .bench.' "$base/main/$v.log" && test -s "$base/../batchlab/profile-on-$v";do
   if grep -qsE '^error|test result: FAILED' "$base/main/$v.log" "$base/'''+key.split('/')[0]+'''/$v-test.log";then exit 1;fi
   sleep 12
 done
 ./measure "$1" "$v" $panels
 touch "all-$v-$1.done"
done
'''
 else:
    s=s.replace("'source12','segments12'",','.join(repr(v) for v in variants)).replace('all-segments12-',f'all-{variants[-1]}-').replace("variant=='source12'","variant=='"+variants[0]+"'")
 (out/p.name).write_text(s)
 if p.name in ('measure','go','run'): (out/p.name).chmod(0o700)
subprocess.run('sha256sum measure run go *.py *.tsv plans/*.txt >preregistered',shell=True,check=True,cwd=out)
