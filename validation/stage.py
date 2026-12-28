"""Build a validation-only tree. Exclude external text, temporary builds and stale trial controls."""
from pathlib import Path
import shutil
import json, hashlib

root=Path(__file__).resolve().parent
flow=root.parent/'flow'
bench=root.parent/'batchlab'
out=root/'archive'/'validation'
out.mkdir(parents=True,exist_ok=True)
def file(src,dst):
    assert src.is_file() and not src.is_symlink(),src
    if src.suffix in {'.bin','.json','.pyc','.docs','.rules','.conllu','.txt.gz','.zst','.o','.rlib'}:return
    if src.name in {'current.report','s2-check.log','e2-all-initial.log','error.log','error.tsv','s2-check-all.log'}:return
    data=src.read_bytes()
    if b'\0' in data:return
    if src.name!="stage.py" and any(key in data for key in [b'github_pat_',b'ghp_',b'GITHUB_TOKEN=',b'BEGIN OPENSSH PRIVATE',b'Bearer ']):raise ValueError(src)
    target=out/dst
    target.parent.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(src,target)
    target.chmod(0o755 if src.stat().st_mode & 0o111 else 0o644)
def tops(base,sub):
    for p in (base/sub).iterdir():
        if p.is_file():file(p,Path(sub)/p.name)
for directory in ['dispatch','architect','history','critical','partial-log','continuations-log','scope-log','witness-log','early','row-recheck','large-log','counter','hold','plans']:
    tops(root,directory)
for directory in ['confirm-log','kit']:
    tops(flow,directory)
for directory in ['qa','results']:
    for p in (root/directory).rglob('*'):
        if p.is_file() and not (directory=='qa' and (p.relative_to(root).parts[1] in ('delivery','offset') or (p.relative_to(root).parts[1]=='103ed1b' and 'bindings' in p.parts) or len(p.relative_to(root).parts)>5)) and not set(p.parts).intersection({'inputs','__pycache__','joint','extra','diverse','data','target','.git'}):
            file(p,p.relative_to(root))
for file_name in ['panel','finish-panels','tail-panels','tail-rev','repeat-tail','queue-tail','tail-qa','key-panels','run','variant','recheck','repeat','repeat-offset','repeat-key','queue-repeats','collect-offset','collect-key','meter','check.py','stage.py','robustness.py','sensitivity.py','key-rev','final-rev','replay.py','audit.py','labels','experiments.py','release.py','ir.py','package']:
    if (root/file_name).exists():file(root/file_name,file_name)
for name in ['summary.py','dispatch-log/work.py','dispatch-log/frames.py']:
    file(flow/name,name)
for p in (root/'runs').glob('*.tsv'):
    if 'trial-' not in p.name and p.stat().st_size>250 and p.with_suffix('.log').exists():
        file(p,Path('runs')/p.name)
for label in ['horizon-start','horizon-stagesparse','horizon-delivery','horizon-offset','horizon-key-ids','horizon-char-tail','horizon-release']:
    for p in (bench/'raw'/label).glob('*/ir.tsv'):
        file(p,Path('ir')/label/p.parent.name/p.name)
with (out/'builds.tsv').open('w') as f:
    print('binary','sha256','engine_fresh','bench_fresh',sep='\t',file=f)
    for p in sorted(bench.glob('*-horizon-*.json')):
        exe=p.with_suffix('')
        if not exe.exists():continue
        try: rows=[json.loads(l) for l in p.read_text().splitlines()]
        except ValueError:continue
        marks={row['target']['name']:str(row['fresh']) for row in rows if 'fresh' in row}
        print(exe.name,hashlib.sha256(exe.read_bytes()).hexdigest(),marks.get('matcher_rs','-'),marks.get(exe.name.split('-')[0],'-'),sep='\t',file=f)
print('Staged',sum(1 for p in out.rglob('*') if p.is_file()),'files')
