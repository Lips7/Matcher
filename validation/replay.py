"""Replay the Unicode, literal, joined-expression and cross-language panels."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
from subprocess import run, check_output, DEVNULL
import sys
import tempfile
import shutil

root = Path(__file__).resolve().parent
repo = root.parent
kit = root / 'kit'


def verify(folder, name):
    for row in (kit/name).read_text().splitlines():
        digest, path = row.split()
        if sha256((folder/path).read_bytes()).hexdigest() != digest:
            raise ValueError('different input ' + path)


def worker(rev, directory, trial=None):
    checkout = directory/(trial or rev)
    run(['git','worktree','add','--detach',checkout,rev], cwd=repo, check=True)
    try:
        if trial:
            run(['git','apply',root/'analysis'/(trial+'.patch')],cwd=checkout,check=True)
        run(['git','apply',kit/'extended.patch'], cwd=checkout, check=True)
        output = check_output(
            ['cargo','build','--locked','--profile','bench','-p','matcher_rs','--bench','profile',
             '--message-format=json-render-diagnostics'], cwd=checkout,
            env=dict(os.environ, CARGO_TARGET_DIR=str(directory/('target-'+(trial or rev)))))
        return next(r['executable'] for r in map(json.loads, output.splitlines())
                    if r.get('executable') and r['target']['name']=='profile')
    finally:
        run(['git','worktree','remove','--force',checkout], cwd=repo, check=True)


def verify_tree(folder, panel):
    expected = {name:digest for digest,name in (line.split() for line in (kit/'stage2.sha256').read_text().splitlines())}[panel]
    h = sha256()
    for f in sorted(p for p in folder.rglob('*') if p.is_file()):
        name = f.relative_to(folder).as_posix().encode()
        data = f.read_bytes()
        h.update(len(name).to_bytes(8, 'big')); h.update(name)
        h.update(len(data).to_bytes(8, 'big')); h.update(data)
    if h.hexdigest() != expected:
        raise ValueError(f'{panel} dataset checksum mismatch: {h.hexdigest()}')


def prepare(panel, out, inputs):
    def generate(script,*args):
        run([sys.executable,kit/script,*args],cwd=out,check=True)
    if panel=='fan':
        generate('fan.py',out)
        return out/'data'
    if panel.startswith(('blind-','share-')):
        source=prepare('rules-eval',out,inputs)
        name=panel.partition('-')[0]
        generate(name+'/generate.py',source,out/name)
        verify(out/name,name+'/'+name+'.sha256')
        return out/name/'data'
    if panel.startswith(('blend-','large-')):
        for name in ('natural','novel'):
            (out/name).mkdir()
        natural=prepare('natural-other',out/'natural',inputs)
        novel=prepare('novel-s',out/'novel',inputs)
        if panel.startswith('large-'):
            generate('large.py',out,natural,novel)
            verify(out/'large','large.sha256')
            return out/'large/data'
        base=out/'novel'
        shutil.copytree(kit/'blend/plans',out/'plans')
        generate('blend.py',out,base/'horizon/scope-log/ordinary',base/'flow/data',
                 base/'flow/confirm-log/work/data',base/'horizon/hold/data',natural,natural,novel,novel)
        verify(out/'blend','blend/sums.sha256')
        return out/'blend/data'
    if panel.startswith(('gaps','challenge-')):
        source=prepare('novel-s',out,inputs)
        if panel.startswith('gaps'):
            generate('lengths.py',source,out/'gaps')
            return out/'gaps/data'
        generate('shared.py',out/'shared/data',source)
        return out/'shared/data'
    (out/'plans').mkdir()
    if panel.startswith(('cooccur','separate','scale-')):
        if inputs:
            (out/'inputs').symlink_to(inputs.resolve(),target_is_directory=True)
        else:
            generate('fetch_unseen.py')
        verify(out,'original.sha256')
        generate('cooccur.py',out/'inputs',out)
        data=out/'cooccur/data'
        verify_tree(data,'cooccur')
        if panel.startswith('scale-'):
            generate('scale.py',data,out)
            data=out/'scale/data'
            verify_tree(data,'scale')
        if panel.startswith('separate'):
            generate('one_scope.py',data,out)
            data=out/'separate/data'
            verify_tree(data,'separate')
        return data
    if panel.startswith('structural'):
        data=out/'data'
        for script in ('structural.py','other-structural.py'):
            run([sys.executable,kit/script,data],cwd=out,check=True,stdout=DEVNULL)
        verify_tree(data,'structural')
        return data
    if panel == 'ranges':
        for name in ('natural','novel'):
            (out/name).mkdir()
        compound=prepare('natural-retest',out/'natural',inputs)
        novel=prepare('novel-s',out/'novel',inputs)
        ordinary=out/'novel/horizon/scope-log/ordinary'
        generate('ranges.py',out,compound,novel,ordinary)
        data=out/'ranges/data'
        verify_tree(data,'ranges')
        return data
    if panel.startswith('extra'):
        generate('extra.py',out)
        return out/'data'
    if panel.startswith('core-'):
        folder=Path(os.environ.get('MATCHER_BENCH_DATA',repo/'target/bench-data'))
        if not folder.is_dir():
            raise SystemExit('Run python3 scripts/perf/prepare_bench.py --verify in the repository or set MATCHER_BENCH_DATA.')
        return folder.resolve()
    if panel.startswith(('rules-', 'fresh-', 'confirm-', 'hold-', 'novel-', 'solo-', 'veto-')):
        args = [sys.executable,root/'latin/prepare.py',out]
        if inputs: args.extend(['--inputs',inputs.resolve()])
        run(args,check=True)
        if not panel.startswith('novel-'):
            folder = dict(hold='horizon/hold/data', rules='horizon/scope-log/ordinary',
                fresh='flow/data',confirm='flow/confirm-log/work/data', solo='solo', veto='veto')
            return out/folder[panel.split('-')[0]]
    if panel.startswith(('novel-', 'language-')):
        extra = out/'extra'
        extra.mkdir()
        (extra/'tree').symlink_to(repo,target_is_directory=True)
        (extra/'plans').mkdir()
        name = panel.partition('-')[0]
        if name == 'novel':
            corpus, script = out/'rethink/third','generate.py'
            fetch, prep, raw, generated = 'fetch.py','make_ud.py','input.sha256','ud.sha256'
        else:
            corpus, script = out/'main/unseen','language.py'
            fetch, prep, raw, generated = 'fetch_unseen.py','unseen.py','original.sha256','cases.sha256'
        corpus.mkdir(parents=True)
        (corpus/'plans').mkdir()
        if inputs:
            (corpus/'inputs').symlink_to(inputs.resolve(),target_is_directory=True)
        else:
            run([sys.executable,kit/fetch], cwd=corpus,check=True)
        verify(corpus,raw)
        run([sys.executable,kit/prep], cwd=corpus,check=True)
        verify(corpus,generated)
        shutil.copyfile(kit/script,extra/script)
        run([sys.executable,extra/script],cwd=extra,check=True)
        verify(extra/name/'external',name+'.sha256')
        return extra/name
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
    parser.add_argument('panel',choices=sorted({p.stem for p in root.glob('*/plans/*.txt')}))
    parser.add_argument('--trial',help='rebuild one archived candidate against the baseline')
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
    panel=root/('candidates' if args.trial not in (None,'bounded','defer') else 'main')
    if not (panel/'plans'/(args.panel+'.txt')).exists():
        parser.error('panel requires --trial and a measured candidate')
    data=prepare(args.panel,out,args.inputs)
    cells=(panel/'plans'/(args.panel+'.txt')).read_text().splitlines()[:args.limit]
    env = dict(os.environ)
    if data is not None: env['MATCHER_BENCH_DATA']=str(data)
    with tempfile.TemporaryDirectory() as d:
        if args.bins:
            a,b=(v.resolve() for v in args.bins)
        else:
            base,release=(kit/'revisions').read_text().splitlines()
            if panel.name == 'candidates':
                base=(kit/'pilots').read_text().strip()
            if args.trial:
                available={line.split()[2] for line in (panel/'results/labels').read_text().splitlines()
                           if line.split()[1]==args.panel and line.split()[2]!='aa'}
                if args.trial not in available: parser.error('unmeasured trial')
            a=worker(base,Path(d))
            b=worker(base if args.trial else release,Path(d),args.trial)
        configs={tuple(line.split()[-3:]) for line in (panel/'results/labels').read_text().splitlines()
                 if line.split()[1] == args.panel}
        (ms,blocks,pairs), = configs
        for tag,side in [('aa',a),('ab',b)]:
            run([sys.executable,repo/'scripts/perf/native_pair.py',a,side,out/(tag+'.tsv'),
                 '--cpu',str(args.cpu),'--pairs',pairs,'--blocks',blocks,'--ms',ms,*cells],
                cwd=repo,env=env,check=True)
    run([sys.executable,repo/'scripts/perf/native_report.py',out/'ab.tsv','--control',out/'aa.tsv','--costs','--clocks'],check=True)


if __name__=='__main__':
    main()
