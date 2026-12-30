from pathlib import Path
import csv,hashlib,subprocess
root=Path(__file__).resolve().parent
old=root.parents[1]/'twentyfifth'
plans=root/'plans';plans.mkdir(exist_ok=True)
(root/'runs').mkdir(exist_ok=True)
rows=list(csv.reader((root/'data/external/index.tsv').open(),delimiter='\t'))
assert len(rows)==40
for cpu,lang in enumerate(('et','fi','pl','sr','tr')):
    for slot,band in enumerate(('short','medium')):
        keys=[f'external/{name}/{op}' for name,_,_,_ in rows if name.startswith(lang+'-'+band+'-') for op in ('find','batch_find','find_all_into','batch_find_all')]
        assert len(keys)==16
        keys.sort(key=lambda k:hashlib.sha256(k.encode()).digest())
        (plans/f'{cpu}-{slot}.txt').write_text(''.join(k+'\n' for k in keys))
s=(old/'hold/ordinal25/run').read_text().replace('twentyfifth/hold/ordinal25','twentysixth/dependencies').replace('twentyfifth/hold/data','twentysixth/dependencies/data').replace('ordinal25','joint26')
s=s[:s.index('until test')]+'''sha256sum --quiet -c frozen
test "$(wc -l < routes.tsv)" = 41
until test -f ../joint26-verified.done;do sleep 10;done
'''+s[s.index('if [[ ! -e workers'):]
(root/'run').write_text(s)
s=(old/'paired.py').read_text().replace("target=op=='find_all' or (variant=='mixed' and op=='match_ids')","target=op=='find'").replace("label in ('all',r['band']","label in ('all',r['size'][:-2] if r['size'].endswith('64') else r['size'][:-3],r['band']")
(root/'report.py').write_text(s)
subprocess.run('sha256sum run report.py plan.py plans/*.txt frozen routes.tsv >preregistered',shell=True,cwd=root,check=True)
