from pathlib import Path
import sys,shutil,subprocess
root=Path(__file__).resolve().parent
prior=root.parent/'twentyfifth'
v=sys.argv[1]
assert v.isalnum()
d=root/('hold-'+v)
d.mkdir()
(d/'runs').mkdir()
shutil.copytree(prior/'hold/ordinal25/plans',d/'plans')
run=(prior/'hold/ordinal25/run').read_text().replace('twentyfifth/hold/ordinal25','twentysixth/hold-'+v).replace('ordinal25',v)
run=run[:run.index('until test')] + '''until test -f ../'''+v+'''-oracle.done;do sleep 15;done
cmp "$O/twentyfifth/hold/oracle.tsv" "../'''+v+'''-hold.tsv"
(cd "$MATCHER_BENCH_DATA/external";sha256sum --quiet -c ../../generated.sha256)
''' +run[run.index('if [[ ! -e workers'):]
(d/'run').write_text(run)
subprocess.run('sha256sum run plans/*.txt >preregistered',shell=True,cwd=d,check=True)
