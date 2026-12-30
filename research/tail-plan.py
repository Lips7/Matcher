"""Use matched row order and CPU from the earlier frequent-word frame."""
from pathlib import Path
import subprocess
root=Path(__file__).resolve().parent
for v in ['plain27','probe27','stream27','adaptive27']:
    src=root/(v+'-hold');d=root/(v+'-tail');d.mkdir()
    (d/'runs').mkdir();(d/'plans').mkdir()
    for file in (src/'plans').glob('*.txt'):
        (d/'plans'/file.name).write_text(file.read_text().replace('-r48-','-t48-').replace('-r256-','-t256-'))
    s=(src/'run').read_text().replace(v+'-hold',v+'-tail').replace('twentyfifth/hold/data','twentyseventh/tail/data')
    s=s[:s.index('cmp ')]+'''test -s ../tail/oracle.tsv
'''+s[s.index('(cd "$MATCHER_BENCH_DATA'):]
    (d/'run').write_text(s)
    (d/'report.py').write_text((src/'report.py').read_text())
    subprocess.run('sha256sum run report.py plans/*.txt ../tail/generated.sha256 >preregistered',shell=True,cwd=d,check=True)
