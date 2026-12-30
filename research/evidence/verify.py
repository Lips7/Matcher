"""Offline comparison. Optional panel argument reruns both independent models."""
from argparse import ArgumentParser
from hashlib import sha256
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ap = ArgumentParser()
ap.add_argument("repo", type=Path)
ap.add_argument("--panel", type=Path, help="prepared panel directory containing cross.tsv")
ap.add_argument("--history", action="store_true", help="require historical archive refs")
ap.add_argument("--scratch", type=Path, default=Path.cwd())
args = ap.parse_args()
base = '7859a5c66b6b98ce217f8ef84878ca69a26b8e0b'
root = Path(__file__).resolve().parent
repo = args.repo.resolve()

def contents(name):
    return (root / name).read_bytes()

def run(*command, cwd):
    env = dict(os.environ, GIT_CEILING_DIRECTORIES=str(cwd.resolve().parent))
    return subprocess.run(command, cwd=cwd, env=env, check=True,
                          stdout=subprocess.PIPE).stdout

def same(label, got):
    if got != contents(label):
        raise ValueError('Mismatch in '+label)

for line in contents('SHA256SUMS').decode().splitlines():
    digest, name = line.split('  ')
    assert sha256(contents(name)).hexdigest()==digest, name
print('Evidence digest list checked')

def patch(tree, filename, fresh=True):
    lines = contents(filename).decode().splitlines()
    files = {}
    for n,line in enumerate(lines):
        if not line.startswith('diff --git '):
            continue
        name = line.split()[2][2:]
        assert name.startswith('matcher_rs/') and '..' not in Path(name).parts
        versions = re.fullmatch(r'index (\w{8})\.\.(\w{8}) 100644', lines[n+1])
        before, after = versions.groups()
        dest = tree/name
        if fresh:
            dest.parent.mkdir(exist_ok=True,parents=True)
            dest.write_bytes(run('git','show',base+':'+name,cwd=repo))
        assert run('git','hash-object',dest,cwd=tree).decode().startswith(before)
        files[dest] = after
    run('git','apply','--no-index','--whitespace=error-all',root/filename,cwd=tree)
    assert files
    for dest,after in files.items():
        assert run('git','hash-object',dest,cwd=tree).decode().startswith(after)
    print(filename, 'verified', len(files),'changed blobs')

with tempfile.TemporaryDirectory(dir=args.scratch.resolve()) as d:
    d = Path(d)
    for name in ('ready25','literal25','ordinal25'):
        patch(d/name, name+'-all.patch')
    patch(d/'literal25','ordinal25-delta.patch',fresh=False)
    for p in (d/'ordinal25').rglob('*.rs'):
        assert p.read_bytes()==(d/'literal25'/p.relative_to(d/'ordinal25')).read_bytes()
    if args.history:
        same('history.txt',run(sys.executable,'-B',root/'history.py',repo,cwd=d))
        print('Historical patch search matches')
    if args.panel:
        panel = args.panel.resolve()
        for name in ('ready','exposure'):
            same(name+'.txt',run(sys.executable,'-B',root/(name+'.py'),repo,panel,cwd=d))
            same(name+'.tsv',(d/(name+'.tsv')).read_bytes())
        same('audit.txt',run(sys.executable,'-B',root/'audit.py',repo,panel,root/'oracle.tsv',cwd=d))
        print('Panel hashes, models and baseline output counts match')
