"""Tie the paired workers to replayable sources via an isolated Git index."""
from hashlib import sha256
import json
import os
from pathlib import Path
from subprocess import check_output
import sys
from tempfile import TemporaryDirectory

here = Path(__file__).resolve().parent
repo = Path.cwd()
base, release = (here / 'kit/revisions').read_text().splitlines()
original = (here / 'kit/expanded').read_text().splitlines()[0]
inputs = ['Cargo.lock', 'Cargo.toml', 'matcher_rs/Cargo.toml', 'matcher_rs/build.rs',
          'matcher_rs/src', 'matcher_rs/benches']


def fingerprint(checkout, revision, patches, snapshot=False):
    with TemporaryDirectory() as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=str(Path(tmp) / 'index'))
        def git(*args):
            return check_output(['git', *args], cwd=checkout, env=env)
        git('read-tree', revision)
        if snapshot:
            git('add', '-f', '--', *inputs)
        else:
            for patch in patches:
                git('apply', '--cached', patch)
        return sha256(git('ls-files', '--stage', '-z', '--', *inputs)).hexdigest()


def spec(worker):
    patches = [here / 'kit/extended.patch']
    if worker == 'ax-isolated':
        return original, patches
    if worker == 'on-views11':
        return release, patches
    patches.insert(0, here / 'analysis' / (worker.removeprefix('on-') + '.patch'))
    return release, patches


def collect(bins, names):
    for name in sorted(names):
        exe = bins / ('profile-' + name)
        log = exe.with_suffix('.json')
        result, = (r for r in map(json.loads, log.read_text().splitlines())
                   if r.get('executable') and r['target']['name'] == 'profile')
        source = Path(result['target']['src_path']).parents[2]
        rev, patches = spec(name)
        disk = fingerprint(source, rev, [], snapshot=True)
        planned = fingerprint(repo, rev, patches)
        if disk != planned:
            raise ValueError(f'Source differs from replay for {name} in {source}')
        print(name, rev, planned, sha256(exe.read_bytes()).hexdigest(),
              sha256(log.read_bytes()).hexdigest(), sep='\t', flush=True)


def verify():
    actual = set()
    binaries = {}
    for line in (here / 'workers.tsv').read_text().splitlines():
        name, rev, digest, exe, build = line.split()
        expected, patches = spec(name)
        if rev != expected or fingerprint(repo, rev, patches) != digest:
            raise ValueError('Cannot reproduce worker sources for ' + name)
        if name in actual or len(exe) != 64 or len(build) != 64:
            raise ValueError('Invalid worker record for ' + name)
        binaries[name] = exe
        actual.add(name)
    wanted = {item for log in here.glob('*/results/labels')
              for row in log.read_text().splitlines() for item in row.split()[3:5]}
    if (here/'repeats').exists():
        wanted.add('on-full13')
        for line in (here/'repeats/workers.sha256').read_text().splitlines():
            digest,path=line.split()
            assert binaries[Path(path).name.removeprefix('profile-')]==digest
    wanted.add("on-switch17")
    if (here/"crossover/worker.sha256").read_text().split()[0] != binaries["on-switch17"]:
        raise ValueError("diagnostic binary")
    if wanted != actual:
        raise ValueError('Worker mismatch ' + str(wanted ^ actual))
    for file in here.glob('*/results/labels'):
        folder=file.parent.parent
        for row in file.read_text().splitlines():
            _,panel,role,a,b,*_ = row.split()
            sig=folder/'runs'/f'{panel}-{role}.digests'
            fingerprints=[line.split()[0] for line in sig.read_text().splitlines()]
            plan=folder/'plans'/f'{panel}.txt'
            if fingerprints != [binaries[a],binaries[b],sha256(plan.read_bytes()).hexdigest()]:
                raise ValueError('Worker or plan mismatch for '+str(sig))
    print('Verified sources of' , len(actual), 'timing workers')


if __name__ == '__main__':
    if len(sys.argv) > 1:
        collect(Path(sys.argv[1]),sys.argv[2:])
    else:
        verify()
