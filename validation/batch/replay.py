"""Replay one measured batch pilot on a detached c85ef090 worktree."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess as sp
import sys
import tempfile

ROOT=Path(__file__).resolve().parent
REV="c85ef090"
def worker(repository,tag,temp):
    src=temp/"src"
    sp.run(["git","worktree","add","--detach",src,REV],cwd=repository,check=True)
    try:
        for patch in (["extended"] if tag=="base" else ["extended",tag]):
            sp.run(["git","apply",ROOT/(patch+".patch")],cwd=src,check=True)
        (src/"matcher_rs/src/lib.rs").touch()
        (src/"matcher_rs/benches/profile.rs").touch()
        built=sp.check_output(["cargo","build","--locked","--profile","bench","-p","matcher_rs",
                                "--bench","profile","--message-format=json-render-diagnostics"],
                            cwd=src,env=dict(os.environ,CARGO_TARGET_DIR=str(temp/"target"),CARGO_BUILD_JOBS="1"))
        exe=next(Path(r['executable']) for r in map(json.loads,built.splitlines()) if
                r.get('executable') and r.get('target',{}).get('name')=="profile")
        return Path(shutil.copy2(exe,temp/tag))
    finally:
        sp.run(["git","worktree","remove","--force",src],cwd=repository,check=True)

def prepare(args,temp):
    if args.data:return args.data.resolve()
    if args.panel.startswith(("core-","builtin-")):
        return Path(os.environ.get("MATCHER_BENCH_DATA",args.repo/"target/bench-data")).resolve()
    if not args.kit.is_file():
        raise SystemExit("Provide --data or --kit pointing at the parent validation/replay.py")
    spec=importlib.util.spec_from_file_location("kit",args.kit.resolve())
    kit=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(kit)
    kit.repo=args.repo
    folder=temp/"fixtures"
    folder.mkdir()
    data=kit.prepare(args.panel.replace("raw-","novel-"),folder,args.inputs)
    if args.panel.startswith("raw-"):
        sp.run([sys.executable,ROOT/"raw.py",data,temp/"raw"],check=True)
        return temp/"raw"
    return data

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("variant",choices=["hits","signed","bounded","ready","guarded"])
    p.add_argument("panel")
    p.add_argument("output",type=Path)
    p.add_argument("--repo",type=Path,default=Path.cwd())
    p.add_argument("--kit",type=Path,default=ROOT.parent/"replay.py")
    p.add_argument("--data",type=Path,help="prepared panel root containing external/index.tsv, or built-in data root")
    p.add_argument("--inputs",type=Path)
    p.add_argument("--bins",nargs=2,type=Path)
    p.add_argument("--cpu",type=int,default=min(os.sched_getaffinity(0)))
    p.add_argument("--limit",type=int)
    args=p.parse_args()
    args.repo=args.repo.resolve()
    args.output=args.output.resolve()
    os.sched_setaffinity(0,{args.cpu})
    if not (ROOT/"runs"/f"{args.panel}-{args.variant}.tsv").is_file():p.error("no archived comparison for that combination")
    cells=(ROOT/"plans"/f"{args.panel}.txt").read_text().splitlines()[:args.limit]
    args.output.mkdir(parents=True)
    with tempfile.TemporaryDirectory() as d:
        temp=Path(d)
        data=prepare(args,temp)
        left,right=args.bins or [worker(args.repo,v,temp) for v in ("base",args.variant)]
        pairs,blocks,ms = ("3","6","8") if args.panel=="core-repeat" else ("2","4","3")
        for variant,exe in [("aa",left),("ab",right)]:
            sp.run([sys.executable,ROOT/"native_pair.py",left.resolve(),exe.resolve(),
                    args.output/f"{variant}.tsv","--cpu",str(args.cpu),"--pairs",pairs,"--blocks",blocks,
                    "--ms",ms,*cells],cwd=args.repo,env=dict(os.environ,MATCHER_BENCH_DATA=str(data)),check=True)
    sp.run([sys.executable,ROOT/"native_report.py",args.output/"ab.tsv","--control",
            args.output/"aa.tsv","--costs"],check=True)
if __name__=='__main__':
    main()
