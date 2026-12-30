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
for part in ('lean-pair','held-labels','counted','subscribers','heads'):
    folder=here/part
    if not (folder/'checksums.sha256').exists():continue
    if part=='counted':
        check(folder,'compare')
    else:
        for stage in ('audits','comparisons','clocks'):check(folder,stage)
        if part=='lean-pair':check(folder,'label-costs',None,str(folder))
        elif part=='held-labels':
            assert check_output([sys.executable,'-B',here/'word-check/emit.py'])==(folder/'corrected.tsv').read_bytes()
            check(folder,'validated')
        else:check(folder,'strata')
        if part in ('subscribers','heads'):
            for stage in ('balanced','proof'):check(folder,stage)
            names=['rows15','evidence15'] if part=='subscribers' else ['links15']
            check(here/'costs','score',part,str(folder),*names)
    tables+=len(list((folder/'runs').glob('*.tsv')))
check(here/'analysis/label-work','compare','totals')
print(tables,'native tables verified')
if (here/'pair-gap/full/summary.tsv').exists():
    from tempfile import TemporaryDirectory
    from shutil import copytree
    folder=here/'pair-gap'
    with TemporaryDirectory() as tmp:
        out=Path(tmp)/'full'
        copytree(folder/'full',out)
        for file in out.glob('*.tsv'):file.unlink()
        data=check_output([sys.executable,'-B',folder/'offline.py','--out',out],cwd=folder)
        assert data==(folder/'full-report.txt').read_bytes()
        for name in ('programs','pairs','details','summary'):
            file=name+'.tsv'
            if (out/file).read_bytes()!=(folder/'full'/file).read_bytes():raise ValueError(file)
        print('Same-program batch and row comparisons verified')
