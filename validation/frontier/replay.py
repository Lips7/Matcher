"""Replay a plan with two extended profile workers. The data path contains external/."""
import argparse, os, subprocess, sys
from pathlib import Path
root=Path(__file__).resolve().parent
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('plan')
p.add_argument('base',type=Path)
p.add_argument('trial',type=Path)
p.add_argument('data',type=Path)
p.add_argument('out',type=Path)
p.add_argument('--cpu',type=int,default=min(os.sched_getaffinity(0)))
args=p.parse_args()
cases=(root/'plans'/(args.plan+'.txt')).read_text().splitlines()
args.out.mkdir(exist_ok=False,parents=True)
for side,worker in [('aa',args.base),('trial',args.trial)]:
    out=args.out/f'{side}.tsv'
    subprocess.run([sys.executable,'-B','scripts/perf/native_pair.py',args.base,worker,out,'--cpu',str(args.cpu),'--ms','3','--pairs','2','--blocks','4',*cases],env=dict(os.environ,MATCHER_BENCH_DATA=str(args.data.resolve())),check=True)
subprocess.run([sys.executable,'-B','scripts/perf/native_report.py',args.out/'trial.tsv','--control',args.out/'aa.tsv','--costs'],check=True)
