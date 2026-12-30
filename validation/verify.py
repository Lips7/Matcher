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
for part in ('fusion','engines','reuse-blocks','crossrun','cumulative'):
    folder=here/part
    if not folder.exists():continue
    stages=['audits','comparisons','clocks','strata']
    if part!='crossrun':stages+=['balanced','proof']
    for stage in stages:check(folder,stage)
    tables+=len(list((folder/'runs').glob('*.tsv')))
check(here/'crossover','analyze')
d=here/'measure'
if check_output([sys.executable,'-B','cross.py'],cwd=d,env=dict(os.environ,PYTHONPATH=str(here.parent/'scripts/perf'))) != (d/'crossover.tsv').read_bytes():
    raise ValueError('crossover')
for part in ('crossover','repeats'):
    tables+=len(list((here/part/'runs').glob('*.tsv')))
print(tables,'native tables verified')
if (here/'fusion').exists():check(here/'costs','score','fusion',str(here/'fusion'),'solid16')
if (here/'engines').exists():check(here/'costs','score','engines',str(here/'engines'),'matrix16','owners16')

if (here/'cumulative').exists():check(here/'costs','score','cumulative',str(here/'cumulative'),'solid16')
if (here/'repeats').exists():check(here/'repeats','report')
check(here/'analysis/attribution','split')
if (here/'reuse-blocks').exists():check(here/'costs','score','reuse-blocks',str(here/'reuse-blocks'),'cached16')
