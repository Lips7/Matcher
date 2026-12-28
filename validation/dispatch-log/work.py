from pathlib import Path
import sys,subprocess,time
root=Path(__file__).resolve().parents[2]/'batchlab'
label=sys.argv[1]
suite=root/("suite-"+label)
for i in range(240):
    if suite.is_file(): break
    time.sleep(1)
time.sleep(1)
for plan in sys.argv[2:]:
    group,extra={'holdout':('corpus-dev',['--holdout']),'varheld':('varied',['--holdout'])}.get(plan,(plan,[]))
    out=root/'raw'/label/plan
    subprocess.run([sys.executable,'scripts/perf/panel_ir.py',suite,out,'--focus',group,*extra],check=True)
    print(label,plan,len((out/'ir.tsv').read_text().splitlines())-1,flush=True)
