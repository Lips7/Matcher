"""Replay the independent oracle proof bits without trusting the benchmark schedule."""
from pathlib import Path
import csv, sys, subprocess, os
root=Path(__file__).resolve().parent
oracle=root/'expected.tsv'
with oracle.open() as fp:
    expected={row['cell']:(row['units_per_pass'],row['proof']) for row in csv.DictReader(fp,delimiter='\t')}
assert len(expected)==216
assert set(expected)=={k for file in (root/'plans').glob('*.txt') for k in file.read_text().splitlines()}
if len(sys.argv)>1:
    for k,(units,proof) in expected.items():
        if not k.endswith('find_all_into'):continue
        env=dict(os.environ,MATCHER_BENCH_DATA=str(root.parent.parent/'twelfth/vocabulary/prepared/data'))
        ans=subprocess.run([sys.argv[1],*k.rsplit('/',1),'--paired'],input='0\n',text=True,capture_output=True,env=env,check=True)
        if units+' '+proof not in ans.stdout.splitlines():
            raise ValueError((k,units,proof,ans.stdout,ans.stderr[-190:]))
    print('Checked 27 source fixture fingerprints before timing')
else:
    for variant in ('aa','views11','stream11','combined11'):
        observed={}
        for f in (root/'runs').glob('vocab-*-'+variant+'.tsv'):
            for r in csv.DictReader(f.open(),delimiter='\t'):
                k=r['cell'];proof=(r['units_per_pass'],r['proof'])
                if expected[k]!=proof: raise ValueError((f,k,proof,expected[k]))
                observed[k]=observed.get(k,0)+1
        if set(observed)!=set(expected) or set(observed.values())!={48}:raise ValueError(variant)
        print(variant,len(observed),'registered proof and unit checks passed')
