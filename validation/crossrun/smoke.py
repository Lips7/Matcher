"""Check external worker signatures for both query forms without collecting timings."""
import csv,sys,os,subprocess
from pathlib import Path
root=Path(__file__).resolve().parent
os.environ['MATCHER_BENCH_DATA']=str(Path(sys.argv[1]).resolve())
for w in sys.argv[2:]:
    n=0
    for r in csv.DictReader((root/'expected.tsv').open(),delimiter='\t'):
        a,b=r['cell'].rsplit('/',1)
        p=subprocess.run([w,a,b,'--paired'],text=True,input='1\n0\n',capture_output=True,check=True)
        expected=r['units_per_pass']+' '+r['proof']
        assert p.stdout.splitlines()[-1]==expected,(w,r['cell'],p.stdout,expected)
        n+=1
    assert n==48
    print(w,n,'independent expected signatures verified',flush=True)
