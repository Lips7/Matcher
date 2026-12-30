"""Use the frozen plan and digests. Lanes are exclusive between the two 16th round cohorts."""
from pathlib import Path
import sys,subprocess,shutil
root=Path(__file__).resolve().parent
template=root.parent/'thirteenth/recheck'
def freeze(cohort,base,variants):
    d=root/cohort
    d.mkdir()
    for name in ['results','runs']:(d/name).mkdir()
    shutil.copytree(template/'plans',d/'plans')
    for path in [*template.glob('*.py'),*template.glob('*.tsv'),template/'run',template/'go',template/'measure']:
        s=path.read_text().replace('on-views11','on-'+base).replace('thirteenth/recheck','sixteenth/'+cohort)
        if path.name=='go':
            s=s[:s.index('until test')]+s[s.index('cd "$base/'):]
            s=s[:s.index('for v in')]+"""for v in """+' '.join(variants)+r""";do
 until test -f "$base/sixteenth/$v-verified.done";do
    if grep -qsE '^error|FAILED\.' "$base/sixteenth/$v-run.log" "$base/main/$v.log";then exit 1;fi
    sleep 15
 done
 for panel in $panels;do
    flock "$base/verified/cpu-$1.lock" ./measure "$1" "$v" "$panel"
 done
 touch "all-$v-$1.done"
done
"""
        elif path.name=='run':s=s.replace('reuse13',variants[-1])
        else:s=s.replace("'reuse13'",','.join(repr(v) for v in variants)).replace('if variant=='+','.join(repr(v) for v in variants)+':','if variant=='+repr(variants[0])+':')
        out=d/path.name
        out.write_text(s)
        if path.name in ['run','go','measure']:out.chmod(0o700)
        if path.suffix=='.py':compile(s,str(out),'exec')
    subprocess.run('sha256sum measure run go *.py *.tsv plans/*.txt >preregistered',check=True,cwd=d,shell=True)
freeze('fusion','source12',['solid16'])
freeze('engines','views11',['matrix16','owners16'])
