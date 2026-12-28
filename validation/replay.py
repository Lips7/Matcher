"""Rebuild and retime one UD panel in a fresh output directory on Linux."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
from subprocess import run,check_output
import sys
import tempfile

root=Path(__file__).resolve().parent
repo=root.parent
first='5bd24fe9e23ba30da6e195e137820d2ffebe975d'
last='843829b87fecfbca43d83e49409e335408cee6d9'
recipes={'fresh':('kit','SHA256SUMS'),'confirm':('confirm-log','generated.sha256'),'hold':('hold','data.sha256')}
def verify_data(group,folder):
    kit,manifest=recipes[group]
    for line in (root/kit/manifest).read_text().splitlines():
        expected,name=line.split()
        if sha256((folder/name).read_bytes()).hexdigest()!=expected:
            raise ValueError(name+' checksum differs')
def build(rev,parent):
    wd=parent/rev
    run(['git','worktree','add','--quiet','--detach',wd,rev],cwd=repo,check=True)
    target=parent/('target-'+rev)
    try:
        run(['git','apply',root/'kit/extended.patch'],cwd=wd,check=True)
        result=check_output(['cargo','build','--locked','--profile','bench','-p','matcher_rs','--bench','profile','--message-format=json-render-diagnostics'],cwd=wd,env=dict(os.environ,CARGO_TARGET_DIR=str(target)))
        return next(r['executable'] for r in map(json.loads,result.splitlines()) if r.get('executable') and r['target']['name']=='profile')
    finally:
        run(['git','worktree','remove','--force',wd],cwd=repo,check=True)
def main():
    a=argparse.ArgumentParser(description=__doc__)
    a.add_argument('panel',choices=['fresh','fresh-more','confirm','confirm-more','hold-single','hold-batch','hold-build'])
    a.add_argument('output',type=Path,help='a new directory')
    a.add_argument('--cpu',type=int,default=min(os.sched_getaffinity(0)))
    a.add_argument('--limit',type=int,help='smoke test with the first N cells')
    a.add_argument('--data-root',type=Path,help='directory containing data/external, otherwise download pinned UD sources')
    a.add_argument('--bins',nargs=2,type=Path,metavar=('BASE','CANDIDATE'),help='use existing extended profile workers')
    args=a.parse_args()
    if args.limit is not None and args.limit<1:a.error('use a positive limit')
    out=args.output.resolve();out.mkdir(parents=True)
    key=args.panel.split('-')[0]
    folder=args.data_root.resolve() if args.data_root else out
    if not args.data_root:
        run([sys.executable,root/recipes[key][0]/'prepare.py',out],stdout=(out/'generated.txt').open('w'),check=True)
    verify_data(key,folder)
    env=dict(os.environ,MATCHER_BENCH_DATA=str(folder/'data'))
    cells=(root/'plans'/(args.panel+'.txt')).read_text().splitlines()[:args.limit]
    with tempfile.TemporaryDirectory() as temp:
        base,candidate=([p.resolve() for p in args.bins] if args.bins else [build(rev,Path(temp)) for rev in (first,last)])
        for name,binary in [('aa',base),('ab',candidate)]:
            run([sys.executable,repo/'scripts/perf/native_pair.py',base,binary,out/(name+'.tsv'),'--cpu',str(args.cpu),'--pairs','2','--blocks','4','--ms','3',*cells],cwd=repo,env=env,check=True)
    run([sys.executable,repo/'scripts/perf/native_report.py',out/'ab.tsv','--control',out/'aa.tsv'],check=True)
if __name__=='__main__':main()
