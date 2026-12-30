"""Stage finished panels only. Keep diagnostic workers in the normal source inventory."""
from pathlib import Path
import hashlib,shutil,subprocess,sys,os
O=Path(__file__).resolve().parents[1]
repo=O.parents[1]/'Matcher'
template=O/'sixteenth/package/validation'
bins=O.parent/'batchlab'
os.environ['PYTHONPATH']=str(repo/'scripts/perf')
os.environ['PYTHONDONTWRITEBYTECODE']='1'
run=subprocess.check_call
out=subprocess.check_output
def cp(p,q):
    q.parent.mkdir(exist_ok=True,parents=True)
    if p.is_dir():shutil.copytree(p,q,dirs_exist_ok=True,ignore=shutil.ignore_patterns('__pycache__','*.pyc'))
    else:shutil.copy2(p,q)
groups={'seventeenth':{'contracts':['early17','bitmap17'],'lanes':['strip17']},
'eighteenth':{'placement':['scatter18']},
'nineteenth':{'frontier':['watch19'],'edit':['contact19'],'edit-witness':['protect19'],'pairs':['duo19']},
'twentieth':{'inline-reports':['first20'],'unicode':['cell20'],'sole-reports':['sole20'],'packed':['packed20'],'neighbors':['context20']},
 'twentyfirst':{'id-lanes':['direct21'],'position-lanes':['ordered21']},
 'twentysecond':{'ranges':['update22']},'twentyfourth':{'matrix':['suffix24','nominee24','warm24']}}
diag={'seventeenth':('crossover','switch17'),'eighteenth':('replay','mode18')}
name=sys.argv[1];src=O/name
assert name=='twentysixth'
panels={'earliest':['watch26'],'combined':['joint26'],'paired':['pair26']}
v=src/'package/validation';analysis=v/'analysis';analysis.mkdir(parents=True,exist_ok=True)
for k in ['books','crossed','held','kit','more-prose','reading','vocab','vocabulary','analysis/disjoint.py']:cp(template/k,v/k)
(snap:=v/'replay.py').write_text((template/'replay.py').read_text().replace("('fusion','engines','reuse-blocks','crossrun','cumulative')",repr(tuple(panels))))
cp(Path(__file__),analysis/'stage.py')
for file in ('weights.tsv','weights.py'):cp(template/'costs'/file,v/'costs'/file)
score=(template/'costs/score.py').read_text().replace("name=='solid16'","name in ('watch26','pair26','joint26')").replace("'frontier':","'earliest':").replace("'ranges':","'paired':").replace('on-source12','on-solid16')
(v/'costs/score.py').write_text(score)
verify=(template/'verify.py').read_text().split('tables=0')[0]+'''tables=0
'''
workers=(template/'workers.py').read_text()
names=set()
for group,variants in panels.items():
    p=src/group
    if not (p/'all.done').is_file():continue
    run(['sha256sum','--quiet','-c','preregistered','checksums.sha256'],cwd=p)
    d=v/group
    if not (d/'checksums.sha256').exists():
        for e in p.iterdir():
            if e.name in ('results','plans','run','go','measure','preregistered','all.done') or e.suffix in ('.py','.tsv','.txt'):cp(e,d/e.name)
        for e in (p/'runs').iterdir():
            if e.suffix in ('.tsv','.digests','.done'):cp(e,d/'runs'/e.name)
        cp(p/'checksums.sha256',d/'checksums.sha256')
    run(['sha256sum','--quiet','-c','preregistered','checksums.sha256'],cwd=d)
    for line in (d/'results/labels').read_text().splitlines():names.update(line.split()[3:5])
    verify+=f'''folder=here/{group!r}
for stage in ('audits','comparisons','clocks','strata','balanced','proof'):check(folder,stage)
tables+=len(list((folder/'runs').glob('*.tsv')))
'''
    if variants:
        data=out([sys.executable,'-B',v/'costs/score.py',d,*variants],cwd=repo)
        (v/'costs'/(group+'.txt')).write_bytes(data)
        verify+=f"check(here/'costs','score',{group!r},str(folder),*{variants!r})\n"
if name in diag:
    group,variant=diag[name]
    p=src/group
    if (p/'all.done').exists():
        run(['sha256sum','--quiet','-c','preregistered','worker.sha256',*sorted((p/'runs').glob('*.sha256'))],cwd=p)
        cp(p,v/group)
        names.add('on-'+variant)
        workers=workers.replace('    if wanted != actual:',f'''    wanted.add("on-{variant}")
    if (here/"{group}/worker.sha256").read_text().split()[0] != binaries["on-{variant}"]: raise ValueError("diagnostic worker")
    if wanted != actual:''')
        verify+=f'''check(here/{group!r},'analyze')
tables+=len(list((here/{group!r}/'runs').glob('*.tsv')))
'''
        if group=='crossover':
            cp(src/'switch17-all.patch',v/'switch17-all.patch')
            cp(src/'measure',v/'measure')
            data=out([sys.executable,'-B','cross.py'],cwd=src/'measure')
            (v/'measure/crossover.tsv').write_bytes(data)
            verify+='''folder=here/'measure'
if check_output([sys.executable,'-B','cross.py'],cwd=folder,env=dict(os.environ,PYTHONPATH=str(here.parent/'scripts/perf'))) != (folder/'crossover.tsv').read_bytes(): raise ValueError('crossover')
'''
(v/'verify.py').write_text(verify+"print(tables,'native tables verified')\n")
(v/'workers.py').write_text(workers)
for pattern in ('watch26-all.patch','words26-all.patch','joint26-all.patch','pair26-all.patch','*-isolated.log'):
    for file in src.glob(pattern):
        if file.suffix=='.log' and 'test result: ok' not in file.read_text():continue
        cp(file,analysis/file.name)
if names:
    cp(src/'frontier/actual-7859a5c6.tsv',v/'frontier/actual-7859a5c6.tsv')
    cp(O/'twentyfourth/facts/model.tsv',v/'frontier/model.tsv')
    (v/'evaluate-first.py').write_text((src/'evaluate-first.py').read_text().replace('../twentyfifth/results/weights.tsv','costs/weights.tsv').replace('../twentyfourth/facts/model.tsv','frontier/model.tsv'))
    cp(src/'first-report.txt',v/'first-report.txt')
    (v/'verify.py').write_text((v/'verify.py').read_text().replace("print(tables,", "check(here,'evaluate-first','first-report')\nprint(tables,"))
    for k in sorted(names-{'on-views11'}):
        tag=k.removeprefix('on-')
        data=out(['git','-C',O/'main'/tag,'diff','0cdf6f4f','--','matcher_rs/src'])
        assert data
        (analysis/(tag+'.patch')).write_bytes(data)
    worker=out([sys.executable,'-B',v/'workers.py',bins,*sorted(names)],cwd=repo)
    (v/'workers.tsv').write_bytes(worker)
    run([sys.executable,'-B',v/'workers.py'],cwd=repo)
    provenance=out([sys.executable,'-B',O/'verified/provenance.py',v/'workers.tsv',bins],cwd=repo)
    (v/'provenance.tsv').write_bytes(provenance)
    run("find . -type f ! -name ARCHIVE.sha256 -print0|LC_ALL=C sort -z|xargs -0 sha256sum >ARCHIVE.sha256",cwd=v,shell=True)
