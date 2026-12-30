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
folder=here/'placement'
for stage in ('audits','comparisons','clocks','strata','balanced','proof'):check(folder,stage)
tables+=len(list((folder/'runs').glob('*.tsv')))
check(here/'costs','score','placement',str(folder),*['scatter18'])
check(here/'replay','analyze')
check(here/'replay','report-extra','extra')
tables+=len(list((here/'replay'/'runs').glob('*.tsv')))
print(tables,'native tables verified')
