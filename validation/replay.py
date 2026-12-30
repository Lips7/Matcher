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


def worker(rev, directory, patch=None):
    checkout = directory/(patch or rev)
    run(['git','worktree','add','--detach',checkout,rev], cwd=repo, check=True)
    try:
        if patch:
            run(['git','apply',root/'analysis'/(patch+'.patch')],cwd=checkout,check=True)
        run(['git','apply',kit/'extended.patch'], cwd=checkout, check=True)
        output = check_output(
            ['cargo','build','--locked','--profile','bench','-p','matcher_rs','--bench','profile',
             '--message-format=json-render-diagnostics'], cwd=checkout,
            env=dict(os.environ, CARGO_TARGET_DIR=str(directory/('target-'+(patch or rev)))))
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
    def generate(script,*args,env=None):
        run([sys.executable,kit/script,*args],cwd=out,check=True,env=env)
    if panel.startswith('cross-'):
        import runpy
        prepare('more-fr',out,inputs)
        src=root/'crossed'
        dst=out/'crossed'
        build=runpy.run_path(str(src/'kit/generate.py'))['main']
        build.__globals__.update(ROOT=dst,OUT=dst/'data/external',OLD=out/'more',REPO=repo)
        build()
        for f in ['generated.sha256','pair-audit.tsv']:
            if (dst/f).read_bytes()!=(src/f).read_bytes():
                raise ValueError('Pairwise holdout changed: '+f)
        return dst/'data'
    if panel.startswith('more-'):
        prepare('vocab-fr',out,inputs)
        books=out/'books'
        (books/'kit').symlink_to(root/'books/kit',target_is_directory=True)
        parent=out/'rare'
        parent.mkdir()
        (parent/'prepared').symlink_to(out/'vocabulary',target_is_directory=True)
        target=out/'more'
        source=root/'more-prose'
        shutil.copytree(source/'kit',target/'kit')
        script=target/'kit/generate.py'
        driver=("import runpy,sys; from pathlib import Path; "
                "f=runpy.run_path(sys.argv[1])['main']; "
                "f.__globals__.update(BOOKS=Path(sys.argv[2]),VOCAB=Path(sys.argv[3])); "
                "sys.argv=sys.argv[:1]+sys.argv[4:]; f()")
        run([sys.executable,'-B','-c',driver,script,books,parent,
             '--repo',repo,'--out',target],cwd=out,check=True)
        # Only source-pins.tsv embeds locations outside the output folder.
        def digest(folder):
            return [line for line in (folder/'generated.sha256').read_text().splitlines()
                    if not line.endswith('  source-pins.tsv')]
        def pins(folder):
            return [(kind,key,Path(name).name,digest) for kind,key,name,digest in
                    (line.split(chr(9)) for line in (folder/'source-pins.tsv').read_text().splitlines())]
        if digest(source)!=digest(target) or pins(source)!=pins(target):
            raise ValueError('Changed prose, labels, partitions or source pins')
        run([sys.executable,'-B',root/'analysis/disjoint.py',target,books/'prepared',parent/'prepared'],check=True)
        return target/'data'
    if panel.startswith(('books-','vocab-')):
        if inputs is None:
            raise ValueError('Provide a folder with the three pinned books using --inputs')
        books=out/'books'
        books.mkdir()
        (books/'texts').symlink_to(inputs.resolve(),target_is_directory=True)
        target=books/'prepared'
        run([sys.executable,root/'books/kit/generate.py','--sources',inputs.resolve(),
             '--out',target,'--repo',repo],cwd=out,check=True)
        if (target/'generated.sha256').read_bytes()!=(root/'reading/inputs.sha256').read_bytes():
            raise ValueError('The prose input hashes changed')
        if panel.startswith('vocab-'):
            target=out/'vocabulary'
            # Relocate the original frozen generator without editing it.
            script=root/'vocabulary/kit/generate.py'
            driver=("import runpy,sys; from pathlib import Path; "
                    "f=runpy.run_path(sys.argv[1])['main']; "
                    "f.__globals__['BOOKS']=Path(sys.argv[2]); "
                    "sys.argv=sys.argv[:1]+sys.argv[3:]; f()")
            run([sys.executable,'-B','-c',driver,script,books,
                 '--repo',repo,'--out',target],cwd=out,check=True)
            if (target/'generated.sha256').read_bytes()!=(root/'vocab/inputs.sha256').read_bytes():
                raise ValueError('The vocabulary input hashes changed')
        return target/'data'
    if panel.startswith('held-'):
        target=out/'held'
        cmd=[sys.executable,root/'held/prepare.py','--repo',repo,'--out',target,
             '--debroot',os.environ.get('MATCHER_DEBROOT','/')]
        if inputs:
            cmd.extend(['--cache',inputs.resolve()])
        run(cmd,cwd=out,check=True)
        return target/'data'
    if panel.startswith('outside-'):
        source=inputs.resolve() if inputs else out/'flow/inputs'
        if not inputs:
            run([sys.executable,root/'latin/kit/core.py',out/'flow'],cwd=out,check=True)
        verify(source,'outside/source-inputs.sha256')
        target=out/'outside'
        generate('outside/generate.py','--inputs',source,'--out',target)
        verify(target,'outside/manifest.sha256')
        return target/'data'
    if panel.startswith('context-'):
        folder=out/'origin'
        folder.mkdir()
        natural=prepare('natural-other',folder,inputs.resolve()/'natural' if inputs else None)
        shift=inputs.resolve()/'shift' if inputs else out/'shift-inputs'
        tier=inputs.resolve()/'tier' if inputs else out/'tier/inputs'
        if not inputs:
            generate('shift/fetch.py','--out',shift)
            tier.mkdir(parents=True)
            run([sys.executable,kit/'fetch_tier.py'],cwd=tier.parent,check=True)
        verify(shift,'shift/inputs.sha256')
        for row in (kit/'tier_input.sha256').read_text().splitlines():
            digest, name = row.split()
            if sha256((tier/Path(name).name).read_bytes()).hexdigest() != digest:
                raise ValueError('different tier input '+name)
        target=out/'context'
        generate('context/generate.py','--natural',natural,'--repo',repo,
                 '--shift-inputs',shift,'--tier-inputs',tier,'--out',target)
        verify(target,'context/manifest.sha256')
        return target/'data'
    if panel.startswith('vector-'):
        target=out/'vector'
        target.mkdir()
        ordinary=prepare('rules-eval',out,inputs)
        gen=target/'generate.py'
        shutil.copyfile(kit/'vector/generate.py',gen)
        run([sys.executable,gen,ordinary],cwd=target,check=True)
        verify(target,'vector/manifest.sha256')
        return target/'data'
    if panel == 'paired':
        (out/'unseen').mkdir(parents=True,exist_ok=True)
        source=prepare('unseen',out/'unseen',inputs)
        target=out/'paired'
        generate('paired/miss-review.controls.py',target,env=dict(os.environ,UNSEEN_DATA=str(source)))
        generated=(target/'cases.txt').read_text().splitlines()
        archived=(root/'pilot/plans/paired.txt').read_text().splitlines()
        if generated != archived:
            raise ValueError('paired plan differs from generated controls')
        return target
    if panel.startswith('shift-'):
        source=inputs.resolve() if inputs else out/'shift-inputs'
        if not inputs:
            generate('shift/fetch.py','--out',source)
        verify(source,'shift/inputs.sha256')
        data_root=out/'shift'
        run([sys.executable,kit/'shift/generate.py','--inputs',source,'--out',data_root],cwd=out,check=True)
        verify(data_root,'shift/manifest.sha256')
        return data_root/'data'
    if panel.startswith('real-channels'):
        return prepare('real-eval-real',out,inputs)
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
    parser.add_argument('panel',help='panel basename, such as unseen or natural-other')
    mode=parser.add_mutually_exclusive_group(required=True)
    for cohort in ('fusion','engines','reuse-blocks','crossrun','cumulative'):
        mode.add_argument('--'+cohort, dest=cohort, help='candidate patch from '+cohort)
    parser.add_argument('output',type=Path,help='new directory')
    parser.add_argument('--repo',type=Path,default=repo)
    parser.add_argument('--inputs',type=Path,help='directory of panel inputs or the crate cache for held-*')
    parser.add_argument('--bins',nargs=2,type=Path,help='two extended profile workers')
    parser.add_argument('--cpu',type=int,default=min(os.sched_getaffinity(0)))
    parser.add_argument('--limit',type=int)
    args=parser.parse_args()
    repo=args.repo.resolve()
    out=args.output.resolve()
    out.mkdir(parents=True,exist_ok=True)

    selected,variant=next((k,getattr(args,k)) for k in ('fusion','engines','reuse-blocks','crossrun','cumulative') if getattr(args,k))
    panel_dir=root/selected
    base,release=(kit/'revisions').read_text().splitlines()
    plan_path=panel_dir/'plans'/(args.panel+'.txt')
    if not plan_path.is_file():
        parser.error(f'panel {args.panel!r} is absent from {panel_dir.name}/plans')
    labels_path=panel_dir/'results/labels'
    if not labels_path.is_file():
        parser.error(f'missing {panel_dir.name}/results/labels')
    label_rows=[line.split() for line in labels_path.read_text().splitlines() if line.strip()]
    if variant:
        available={row[2] for row in label_rows if len(row)>=8 and row[1]==args.panel and row[2]!='aa'}
        if variant not in available:
            parser.error(f'{variant!r} is not a labeled variant for {args.panel!r}')
    cells=plan_path.read_text().splitlines()[:args.limit]
    if not cells:
        parser.error('selected panel has no cells')

    data=prepare(args.panel,out,args.inputs)
    env=dict(os.environ)
    if data is not None:
        env['MATCHER_BENCH_DATA']=str(data)
    with tempfile.TemporaryDirectory() as d:
        if args.bins:
            a,b=(v.resolve() for v in args.bins)
        else:
            row, = [r for r in label_rows if r[1]==args.panel and r[2]==variant]
            def scheduled(name):
                if name=='ax-isolated':
                    return worker((kit/'expanded').read_text().splitlines()[0],Path(d))
                if name=='on-views11':
                    return worker(release,Path(d))
                return worker(release,Path(d),name.removeprefix('on-'))
            a,b = (scheduled(name) for name in row[3:5])
        configs={tuple(row[-3:]) for row in label_rows if len(row)>=8 and row[1]==args.panel}
        if len(configs)!=1:
            parser.error(f'expected one timing configuration for {args.panel!r}, found {len(configs)}')
        ms,blocks,pairs=next(iter(configs))
        for tag, sample in (('aa', a), ('ab', b)):
            run([sys.executable,repo/'scripts/perf/native_pair.py',a,sample,out/(tag+'.tsv'),
                 '--cpu',str(args.cpu),'--pairs',pairs,'--blocks',blocks,'--ms',ms,*cells],
                cwd=repo,env=env,check=True)
    run([sys.executable,repo/'scripts/perf/native_report.py',out/'ab.tsv','--control',out/'aa.tsv',
         '--costs','--clocks'],cwd=repo,check=True)


if __name__=='__main__':
    main()
