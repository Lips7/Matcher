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
for sub in ('after','trial','integration','expanded','current','quads','ends'):
    d=folder/sub
    env=dict(os.environ,PYTHONPATH=os.pathsep.join(map(str,[d, folder.parent/'scripts/perf'])))
    jobs=["audits","comparisons","clocks"] + (["strength","costs","parts"] if sub in ("trial","integration") else ["widths"] if sub in ("expanded","current","quads","ends") else [])
    if sub != "after": jobs.append("contrast")
    for name in jobs:
        script=d/name
        report=script.with_suffix('.txt') if script.parent==d else script.parent/'results.txt'
        out=check_output([sys.executable,'-B',script.with_suffix('.py')],cwd=d,env=env)
        if out!=report.read_bytes():
            raise ValueError('Different values from '+str(report))
        print('Reproduced',sub,name,flush=True)
for tool,args,ref in [
    ('walk-work/compare.py', [], 'walk-work/totals.txt'),
    ('joint-work/compare.py', [], 'joint-work/totals.txt'),
    ('calibration/report.py', [], 'calibration/report.txt'),
    ('calibration/sensitivity.py', [], 'calibration/sensitivity.txt'),
]:
    base=folder/'analysis'
    file=base/tool
    env=dict(os.environ,MATCHER_PERF=str(folder.parent/"scripts/perf"))
    out=check_output([sys.executable,'-B',file,*args],cwd=file.parent,env=env)
    if out!=(base/ref).read_bytes():
        raise ValueError('Different metrics in '+ref)
    print('Reproduced',ref,flush=True)
