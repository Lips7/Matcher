"""Build and compare an eight-language UD literal panel in an empty directory."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
from subprocess import run, check_output
import sys
import tempfile

root = Path(__file__).resolve().parent
repo = root.parent
kit = root / 'kit'


def verify(folder, name):
    for row in (kit/name).read_text().splitlines():
        digest, path = row.split()
        if sha256((folder/path).read_bytes()).hexdigest() != digest:
            raise ValueError('different input ' + path)


def worker(rev, directory):
    checkout = directory/rev
    run(['git','worktree','add','--detach',checkout,rev], cwd=repo, check=True)
    try:
        run(['git','apply',kit/'extended.patch'], cwd=checkout, check=True)
        output = check_output(
            ['cargo','build','--locked','--profile','bench','-p','matcher_rs','--bench','profile',
             '--message-format=json-render-diagnostics'], cwd=checkout,
            env=dict(os.environ, CARGO_TARGET_DIR=str(directory/('target-'+rev))))
        return next(r['executable'] for r in map(json.loads, output.splitlines())
                    if r.get('executable') and r['target']['name']=='profile')
    finally:
        run(['git','worktree','remove','--force',checkout], cwd=repo, check=True)


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('panel',choices=['real','real-batch','real-build','natural-cjk','natural-other','natural-cjk-batch','natural-other-batch'])
    p.add_argument('output',type=Path,help='new folder for generated data and results')
    p.add_argument('--inputs',type=Path,help='existing directory containing 16 pinned .conllu files')
    p.add_argument('--bins',nargs=2,type=Path,help='two previously built extended profile workers')
    p.add_argument('--cpu',type=int,default=min(os.sched_getaffinity(0)))
    p.add_argument('--limit',type=int)
    args=p.parse_args()
    out=args.output.resolve()
    out.mkdir(parents=True)
    if args.inputs:
        (out/'inputs').symlink_to(args.inputs.resolve(),target_is_directory=True)
    else:
        run([sys.executable,kit/'fetch.py'],cwd=out,check=True)
    verify(out,'input.sha256')
    run([sys.executable,kit/'make_ud.py'],cwd=out,check=True)
    verify(out,'ud.sha256')
    data=out/'data'
    selector='real-eval-'+args.panel
    if args.panel.startswith('natural-'):
        run([sys.executable,root/'mine/challenge.py',out,out],cwd=out,check=True)
        data=out/'compounds'
        selector=args.panel
        for row in (root/'mine/compounds.sha256').read_text().splitlines():
            digest, name=row.split()
            if sha256((data/'external'/name).read_bytes()).hexdigest()!=digest:
                raise ValueError('different generated file '+name)
    cells=(root/'mine'/'plans'/(selector+'.txt')).read_text().splitlines()[:args.limit]
    env=dict(os.environ,MATCHER_BENCH_DATA=str(data))
    with tempfile.TemporaryDirectory() as d:
        if args.bins:
            a,b=(v.resolve() for v in args.bins)
        else:
            a,b=(worker(rev,Path(d)) for rev in (kit/'revisions').read_text().splitlines())
        for tag,side in [('aa',a),('ab',b)]:
            run([sys.executable,repo/'scripts/perf/native_pair.py',a,side,out/(tag+'.tsv'),
                 '--cpu',str(args.cpu),'--pairs','2','--blocks','4','--ms','3',*cells],
                cwd=repo,env=env,check=True)
    run([sys.executable,repo/'scripts/perf/native_report.py',out/'ab.tsv','--control',out/'aa.tsv'],check=True)


if __name__=='__main__':
    main()
