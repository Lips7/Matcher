"""Create matched is_match or find comparisons against the fully compiled joint candidate."""
from pathlib import Path
import csv,sys,subprocess,hashlib
root=Path(__file__).resolve().parent
r25=root.parent/'twentyfifth'
v,op=sys.argv[1:]
assert op in ('is_match','find') and v.isalnum()
def digest(s):return hashlib.sha256(s.encode()).digest()
for cohort in ('scope','hold'):
    d=root/f'{v}-{cohort}'
    (d/'runs').mkdir(parents=True)
    (d/'plans').mkdir()
    data=r25/('scope/prepared/data' if cohort=='scope' else 'hold/data')
    forms=list(csv.reader((data/'external/index.tsv').open(),delimiter='\t'))
    keys=[name for name,kind,_,_ in forms if kind in ('normalize','mixed')]
    assert len(keys)==(288 if cohort=='scope' else 60)
    for lane in range(5):
        names=sorted(keys,key=digest)[lane::5]
        for i in range(0,len(names),12):
            cells=[f'external/{name}/{api}' for name in names[i:i+12] for api in (op,'batch_'+op)]
            (d/'plans'/f'{lane}-{i//12:02}.txt').write_text(''.join(c+'\n' for c in sorted(cells,key=digest)))
    s=(r25/'hold/ordinal25/run').read_text().replace('twentyfifth/hold/ordinal25','twentyseventh/'+d.name).replace('twentyfifth/hold/data',str(data.relative_to(root.parent))).replace('ordinal25',v).replace('solid16','joint26')
    s=s[:s.index('until test')]+f'''cmp "$O/twentyfifth/{cohort}/oracle.tsv" "../{v}-{cohort}.tsv"
(cd "$MATCHER_BENCH_DATA/external";sha256sum --quiet -c ../../generated.sha256)
'''+s[s.index('if [[ ! -e workers'):]
    (d/'run').write_text(s)
    s=(r25/'paired.py').read_text().replace("kind='target' if target else 'control'","kind=variant")
    (d/'report.py').write_text(s)
    subprocess.run('sha256sum run report.py plans/*.txt >preregistered',shell=True,cwd=d,check=True)
