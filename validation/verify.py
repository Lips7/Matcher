"""Verify the dataset-free archive and reconstruct all top-level comparisons."""
from hashlib import sha256
from pathlib import Path
from subprocess import check_output
import os,sys

folder=Path(__file__).resolve().parent
for row in (folder/'ARCHIVE.sha256').read_text().splitlines():
    digest, path = row.split('  ', 1)
    if sha256((folder/path).read_bytes()).hexdigest() != digest:
        raise ValueError('Checksum failed for '+path)
print('Archive checksums passed',flush=True)
for sub,extra in [('cumulative',['costs','regressions']),('pilot',[]),('candidates',['families','shift_report']),('main',['costs','regressions','shift_report'])]:
    d=folder/sub
    env=dict(os.environ,PYTHONPATH=os.pathsep.join(map(str,[d, folder.parent/'scripts/perf'])))
    jobs=['audits','comparisons','clocks'] + extra
    for name in jobs:
        script=d/name
        report=script.with_suffix('.txt') if script.parent==d else script.parent/'results.txt'
        out=check_output([sys.executable,'-B',script.with_suffix('.py')],cwd=d,env=env)
        if out!=report.read_bytes():
            raise ValueError('Different values from '+str(report))
        print('Reproduced',sub,name,flush=True)

for script,report in [('simulation.py','simulation.txt'),('work/compare.py','work/report.txt')]:
    env=dict(os.environ,PYTHONPATH=str(folder.parent/'scripts/perf'))
    out=check_output([sys.executable,'-B',folder/script],cwd=folder,env=env)
    if out!=(folder/report).read_bytes():
        raise ValueError('Different values from '+report)
    print('Reproduced',report,flush=True)
