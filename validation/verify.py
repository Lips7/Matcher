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
folder=here/'contracts'
for stage in ('audits','comparisons','clocks','strata','balanced','proof'):check(folder,stage)
tables+=len(list((folder/'runs').glob('*.tsv')))
check(here/'costs','score','contracts',str(folder),*['early17', 'bitmap17'])
folder=here/'lanes'
for stage in ('audits','comparisons','clocks','strata','balanced','proof'):check(folder,stage)
tables+=len(list((folder/'runs').glob('*.tsv')))
check(here/'costs','score','lanes',str(folder),*['strip17'])
check(here/'crossover','analyze')
tables+=len(list((here/'crossover'/'runs').glob('*.tsv')))
folder=here/'measure'
if check_output([sys.executable,'-B','cross.py'],cwd=folder,env=dict(os.environ,PYTHONPATH=str(here.parent/'scripts/perf'))) != (folder/'crossover.tsv').read_bytes(): raise ValueError('crossover')
print(tables,'native tables verified')
