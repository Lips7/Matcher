"""Replay one challenge using prepared inputs or the existing validation kit."""
import argparse
from pathlib import Path
from subprocess import run, check_output
import importlib.util
import json
import os
import shutil
import sys
import tempfile
packet=Path(__file__).resolve().parent

def build(args,variant,tmp):
    target=tmp/'target'
    tree=tmp/'work'
    current=args.panel.endswith('-current')
    sha='59ba90e4' if current else '3e2fc231'
    run(['git','worktree','add','--detach',tree,sha],cwd=args.repo,check=True)
    try:
        patches=['extended'] if current else ['extended','proofs']
        if variant!='base':
            patches.append(variant+('-from-release' if current else ''))
        for patch in patches:
            run(['git','apply',packet/(patch+'.patch')],cwd=tree,check=True)
        (tree/'matcher_rs/src/lib.rs').touch()
        (tree/'matcher_rs/benches/profile.rs').touch()
        out=check_output(['cargo','build','--locked','--profile','bench','-p','matcher_rs','--bench','profile','--message-format=json-render-diagnostics'],cwd=tree,
                         env=dict(os.environ,CARGO_TARGET_DIR=str(target),CARGO_BUILD_JOBS='1'))
        exe=next(r['executable'] for r in map(json.loads,out.splitlines()) if r.get('executable') and r['target']['name']=='profile')
        return Path(shutil.copy2(exe,tmp/variant))
    finally:
        run(['git','worktree','remove','--force',tree],cwd=args.repo,check=True)

def prepare(args,tmp):
    if args.prepared:
        return args.prepared.resolve()
    if args.panel.startswith('compact'):
        run([sys.executable,packet/'compact.py',tmp/'compact'],check=True)
        return tmp/'compact'
    if args.novel and not args.panel.startswith('rules-'):
        data=args.novel.resolve()
    else:
        if not args.kit:raise ValueError('Supply --prepared or --kit, or --novel for novel and challenge panels.')
        spec=importlib.util.spec_from_file_location('kit',args.kit.resolve())
        module=importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        module.repo=args.repo
        folder=tmp/'fixtures'
        folder.mkdir()
        kind='rules-short-all' if args.panel.startswith('rules-') else 'novel-short-all'
        data=module.prepare(kind,folder,args.inputs)
    if args.panel.startswith(('rules-','novel-')):return data
    if args.panel.startswith('gaps'):
        run([sys.executable,packet/'lengths.py',data,tmp/'gaps'],check=True)
        return tmp/'gaps/data'
    if args.panel.startswith('raw-'):
        run([sys.executable,packet/'raw.py',data,tmp/'raw'],check=True)
        return tmp/'raw'
    run([sys.executable,packet/'generate.py',tmp/'challenge',data],check=True)
    if (tmp/'challenge/fixtures.sha256').read_bytes() != (packet/'fixtures.sha256').read_bytes():
        raise ValueError('Challenge inputs did not reproduce')
    return tmp/'challenge'

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('panel',choices=sorted(f.stem for f in (packet/'plans').glob('*.txt')))
    p.add_argument('output',type=Path)
    p.add_argument('--variant',default='select',choices=['unify','split','select'])
    p.add_argument('--repo',type=Path,default=Path.cwd())
    p.add_argument('--kit',type=Path,help='parent validation/replay.py')
    p.add_argument('--inputs',type=Path)
    p.add_argument('--prepared',type=Path,help='directory containing prepared external/index.tsv')
    p.add_argument('--novel',type=Path,help='directory containing mixed-case external/index.tsv')
    p.add_argument('--bins',type=Path,nargs=2)
    p.add_argument('--cpu',type=int,default=min(os.sched_getaffinity(0)))
    p.add_argument('--limit',type=int)
    args=p.parse_args()
    if args.panel.endswith('-current') and args.variant!='select':
        p.error('The release comparison uses --variant select.')
    pairs,blocks,ms=('3','6','8') if '-focus' in args.panel else ('2','4','3')
    args.repo=args.repo.resolve()
    out=args.output.resolve()
    out.mkdir(parents=True)
    os.sched_setaffinity(0,{args.cpu})
    with tempfile.TemporaryDirectory() as folder:
        tmp=Path(folder)
        data=prepare(args,tmp)
        cells=(packet/'plans'/(args.panel+'.txt')).read_text().splitlines()[:args.limit]
        base,b=args.bins or [build(args,v,tmp) for v in ('base',args.variant)]
        for tag,other in [('aa',base),('ab',b)]:
            run([sys.executable,packet/'native_pair.py',base.resolve(),other.resolve(),out/(tag+'.tsv'),
                 '--cpu',str(args.cpu),'--pairs',pairs,'--blocks',blocks,'--ms',ms,*cells],cwd=args.repo,
                env=dict(os.environ,MATCHER_BENCH_DATA=str(data)),check=True)
    run([sys.executable,packet/'native_report.py',out/'ab.tsv','--control',out/'aa.tsv','--costs'],check=True)
if __name__=='__main__':main()
