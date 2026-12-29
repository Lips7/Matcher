"""Reconstruct the paired reports from archived samples without downloading any data."""
from hashlib import sha256
from pathlib import Path
import contextlib
import io
import runpy
import sys

folder = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path[:0] = [str(folder/'main'), str(folder.parent/'scripts/perf')]
for row in (folder/'ARCHIVE.sha256').read_text().splitlines():
    digest, path = row.split('  ', 1)
    if sha256((folder/path).read_bytes()).hexdigest() != digest:
        raise ValueError('Checksum failed for '+path)
print('Archive checksums passed',flush=True)
for name in ['audits','summary','aggregate','stats','risk','trials','compare',
             'work/compare','work-final/compare','work-isolated/compare']:
    script=folder/'main'/name
    text=io.StringIO()
    with contextlib.redirect_stdout(text):
        runpy.run_path(str(script.with_suffix('.py')),run_name='__main__')
    report=script.with_suffix('.txt') if script.parent.name=='main' else script.parent/'results.txt'
    if text.getvalue()!=report.read_text():
        raise ValueError('Different values from '+str(report))
    print('Reproduced',name,flush=True)
