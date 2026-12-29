"""Rebuild the expression bench on Linux or time existing extended workers."""
import argparse
import json
import os
from pathlib import Path
from subprocess import run,check_output
import sys
import tempfile

root=Path(__file__).resolve().parent
base='e5f97829404ed8042921be9eeb6d951ff307532a'

def data(name,output):
    family=name.split('-')[0]
    path={'solo':'solo','rules':'horizon/scope-log/ordinary','fresh':'flow/data',
          'confirm':'flow/confirm-log/work/data','hold':'horizon/hold/data',
          'veto':'veto','natural':'compounds'}.get(family)
    return output/path if path else output


def build(repo,workspace,label):
    tree=workspace/label
    run(['git','worktree','add','--detach',tree,base],cwd=repo,check=True)
    try:
        for patch in [root/'kit/extended.patch', *([] if label=='base' else [root/f'{label}.patch'])]:
            run(['git','apply',patch],cwd=tree,check=True)
        result=check_output(['cargo','build','--locked','--profile','bench','-p','matcher_rs',
                             '--bench','profile','--message-format=json-render-diagnostics'],
                            env=dict(os.environ,CARGO_BUILD_JOBS='1',
                                     CARGO_TARGET_DIR=str(workspace/('target-'+label))),cwd=tree)
        return next(row['executable'] for row in map(json.loads,result.splitlines())
                    if row.get('executable') and row['target']['name']=='profile')
    finally:
        run(['git','worktree','remove','--force',tree],cwd=repo,check=True)


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('panel',help='panel name from plans without .txt')
    p.add_argument('data',type=Path,help='prepared data directory')
    p.add_argument('out',type=Path,help='new results directory')
    p.add_argument('--repo',type=Path,default=Path.cwd(),help='Matcher checkout with the baseline revision')
    p.add_argument('--bins',type=Path,nargs=2,help='baseline and candidate extended bench executables')
    p.add_argument('--candidate',choices=['dispatch','slots','presence','veto','vs-veto'],default='dispatch')
    p.add_argument('--limit',type=int)
    p.add_argument('--ms',type=int)
    p.add_argument('--cpu',type=int,default=min(os.sched_getaffinity(0)))
    args=p.parse_args()
    repo=args.repo.resolve()
    perf=repo/'scripts/perf'
    out=args.out.resolve()
    out.mkdir(parents=True)
    os.sched_setaffinity(0,{args.cpu})
    cells=(root/'plans'/f'{args.panel}.txt').read_text().splitlines()[:args.limit]
    env=dict(os.environ,MATCHER_BENCH_DATA=str(data(args.panel,args.data.resolve())))
    schedule=next((r.split()[-3:] for r in (root/'results/labels').read_text().splitlines()
                   if r.split()[1:3]==[args.panel,args.candidate]),('3','4','2'))
    ms,blocks,pairs=schedule
    with tempfile.TemporaryDirectory() as workspace:
        if args.bins:
            left,right=(f.resolve() for f in args.bins)
        else:
            left=build(repo, Path(workspace), 'dispatch' if args.candidate=='vs-veto' else 'base')
            right=build(repo,Path(workspace),args.candidate.removeprefix('vs-'))
        for label,other in [('aa',left),('ab',right)]:
            run([sys.executable,'-B',perf/'native_pair.py',left,other,out/f'{label}.tsv',
                 '--cpu',str(args.cpu),'--pairs',pairs,'--blocks',blocks,'--ms',str(args.ms or ms),
                 *cells],env=env,cwd=repo,check=True)
    run([sys.executable,'-B',perf/'native_report.py',out/'ab.tsv','--control',out/'aa.tsv'],check=True)

if __name__=='__main__':
    main()
