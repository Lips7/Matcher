"""Validate a restored copy offline and reproduce the reports from native rows."""
from pathlib import Path
from hashlib import sha256
from subprocess import check_output
import os,sys
here=Path(__file__).resolve().parent
for line in (here/'ARCHIVE.sha256').read_text().splitlines():
    digest,name=line.split('  ',1)
    if sha256((here/name).read_bytes()).hexdigest()!=digest:
        raise ValueError(name)
def check(directory,name,output=None,*args):
    source=directory/(name+'.py')
    expected=directory/((output or name)+'.txt')
    env=dict(os.environ,PYTHONPATH=os.pathsep.join([str(directory),str(here.parent/'scripts/perf')]))
    data=check_output([sys.executable,'-B',source,*args],cwd=directory,env=env)
    if data != expected.read_bytes():raise ValueError(str(expected))
    print('Reproduced',expected.relative_to(here),flush=True)

tables=0
for part in ('translation','packets','impacts','recheck'):
    folder=here/part
    if not folder.exists():continue
    for stage in ('audits','comparisons','clocks','strata','balanced','proof'):
        check(folder,stage)
    tables+=len(list((folder/'runs').glob('*.tsv')))
check(here,'label-costs')
print(tables,'native tables verified')
if (here/'packets').exists():check(here,'packet-costs')
for part,names in [('translation',['full13','weave13']),('packets',['batch13','batchbudget13']),('impacts',['impact13']),('recheck',['reuse13'])]:
    if (here/part).exists():check(here/'costs','score',part,str(here/part),*names)
from tempfile import TemporaryDirectory
with TemporaryDirectory() as temp:
    env=dict(os.environ,PYTHONPATH=str(here.parent/'scripts/perf'))
    check_output([sys.executable,'-B',here/'impact-measured.py','--reuse','all','--out',temp],cwd=here,env=env)
    files=[p for p in (here/'impact-results-full').glob('*.tsv') if p.name!='static.tsv']
    assert len(files)==6
    for file in files:
        if file.read_bytes()!=(Path(temp)/file.name).read_bytes():raise ValueError(file.name)
    print('Measured attribution verified')
