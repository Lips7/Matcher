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
for sub in ('pilot','ends','statebench','avx','broad','cumulative','equalized','original','reverse'):
    d=folder/sub
    env=dict(os.environ,PYTHONPATH=os.pathsep.join(map(str,[d, folder.parent/'scripts/perf'])))
    jobs=['audits','comparisons','clocks']
    if sub=='reverse': jobs.append('oriented')
    if sub in {'broad','cumulative'}:
        jobs.extend(['costs','strength'])
    if (d/'strata.txt').exists():
        jobs.append('strata')
    for name in jobs:
        report=d/(name+'.txt')
        out=check_output([sys.executable,'-B',d/(name+'.py')],cwd=d,env=env)
        if out!=report.read_bytes():
            raise ValueError('Different values from '+str(report))
        print('Reproduced',sub,name,flush=True)
    if sub in {'pilot','ends','avx','cumulative'}:
        check_output([sys.executable,'-B',folder/'held/check.py','--runs-root',d/'runs'],env=env)
        print('Verified held proofs for',sub,flush=True)

for path,report in [('balanced.py','balanced.txt'),('analysis/work/compare.py','analysis/work/totals.txt'),('analysis/control-work/compare.py','analysis/control-work/totals.txt'),('analysis/placement/report.py','analysis/placement/report.txt')]:
    out=check_output([sys.executable,'-B',folder/path],cwd=folder,env=env)
    if out!=(folder/report).read_bytes():
        raise ValueError('Different results in '+report)
    print('Reproduced',report,flush=True)
