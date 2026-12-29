"""Replay the Unicode, literal, joined-expression and cross-language panels."""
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


def prepare(panel, out, inputs):
    def generate(script,*args):
        run([sys.executable,kit/script,*args],cwd=out,check=True)
    (out/'plans').mkdir()
    if inputs:
        (out/'inputs').symlink_to(inputs.resolve(),target_is_directory=True)
    if panel.startswith('tier'):
        if not inputs: generate('fetch_tier.py')
        verify(out,'tier_input.sha256')
        generate('tier.py')
        verify(out,'tier_cases.sha256')
        return out/'data'
    if panel.startswith('unseen'):
        if not inputs: generate('fetch_unseen.py')
        verify(out,'original.sha256')
        generate('unseen.py')
        verify(out,'cases.sha256')
        return out/'data'
    if not inputs: generate('fetch.py')
    verify(out,'input.sha256')
    generate('make_ud.py')
    verify(out,'ud.sha256')
    if panel.startswith('real-eval-real'):
        return out/'data'
    if panel.startswith(('natural-','ascii-control')):
        generate('challenge.py',out,out)
        verify(out/'compounds/external','compounds.sha256')
        if panel=='ascii-control':
            generate('ascii_control.py',out/'compounds',out/'ascii')
            return out/'ascii'
        return out/'compounds'
    generate('short.py',out)
    generate('prepare.py')
    verify(out/'vocab/external','vocab.sha256')
    if panel.startswith('diverse'):
        generate('diverse.py')
        verify(out/'mix/external','mix.sha256')
        return out/'mix'
    return out/'vocab'


def main():
    global repo
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('panel',choices=['natural-cjk','natural-cjk-batch','natural-other',
        'natural-xb','natural-other-batch','real-eval-real','real-eval-real-batch','ascii-control',
        'vocab-pilot','vocab-further','vocab-bf','vocab-bg','vocab-build','diverse','diverse-away',
        'unseen','unseen-batch','unseen-build','tier','tier-build'])
    parser.add_argument('output',type=Path,help='new directory')
    parser.add_argument('--repo',type=Path,default=repo)
    parser.add_argument('--inputs',type=Path,help='directory of local UD 2.16 conllu inputs')
    parser.add_argument('--bins',nargs=2,type=Path,help='two extended profile workers')
    parser.add_argument('--cpu',type=int,default=min(os.sched_getaffinity(0)))
    parser.add_argument('--limit',type=int)
    args=parser.parse_args()
    repo=args.repo.resolve()
    out=args.output.resolve()
    out.mkdir(parents=True)
    data=prepare(args.panel,out,args.inputs)
    cells=(root/'main/plans'/(args.panel+'.txt')).read_text().splitlines()[:args.limit]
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
    run([sys.executable,repo/'scripts/perf/native_report.py',out/'ab.tsv','--control',out/'aa.tsv','--costs'],check=True)


if __name__=='__main__':
    main()
