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
for part in ('contracts','automata','reverse','shifted','cumulative'):
    folder=here/part
    if not folder.exists(): continue
    stages=['audits','comparisons','clocks']
    if part=='reverse':stages.append('oriented')
    else:stages+=['strata','balanced','proof']
    for stage in stages:check(folder,stage)
    tables+=len(list((folder/'runs').glob('*.tsv')))
check(here/'batch-gap','kit','report','report','--out','runs')
check(here,'witness-summary')
check(here/'analysis/work','compare','totals')
print(tables,'native tables verified')
for root,workers in [('contracts',['source12','segments12']),('automata',['columns12','polar12','gap12']),('shifted',['extended12'])]:
    if (here/root).exists():check(here/'costs','score',root,str(here/root),*workers)
check(here,'concerns')
