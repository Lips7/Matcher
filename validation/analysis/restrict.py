"""Compare recording all ends against reusing existing blocks. Only the first-position API can activate."""
from pathlib import Path
import subprocess
root=Path(__file__).resolve().parent
exec((root/'plan.py').read_text().split("\nfreeze('fusion'")[0])
freeze('reuse-blocks','owners16',['cached16'])
d=root/'reuse-blocks'
for file in (d/'plans').glob('*.txt'):
    lines=[k for k in file.read_text().splitlines() if k.endswith(('/find','/batch_find'))]
    assert lines
    file.write_text(''.join(k+'\n' for k in lines))
for name in ('books','vocab','held'):
    file=d/(name+'.tsv')
    rows=file.read_text().splitlines()
    file.write_text('\n'.join([rows[0]]+[r for r in rows[1:] if '/find\t' in r or '/batch_find\t' in r])+'\n')
    assert len(file.read_text().splitlines())==(51 if name=='held' else 55)
for name in ('proof','balanced'):
    file=d/(name+'.py')
    s=file.read_text().replace(',216)',',54)').replace(',200)',',50)').replace('==1548','==387')
    s=s.replace("['is_match','find','match_ids','find_all']","['find']")
    file.write_text(s)
go=d/'go'
s=go.read_text().replace('for v in cached16;do','''until test -e "$base/sixteenth/owners16-verified.done";do
 if grep -qsE '^error|FAILED' "$base/sixteenth/owners16-run.log";then exit 1;fi
 sleep 12
done
for v in cached16;do''')
go.write_text(s)
print(sum(len(f.read_text().splitlines()) for f in (d/'plans').glob('*.txt')),'cells')
subprocess.run('sha256sum measure run go *.py *.tsv plans/*.txt >preregistered',check=True,cwd=d,shell=True)
