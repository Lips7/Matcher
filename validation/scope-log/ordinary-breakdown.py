"""Show which independent rule families drive the witness tradeoff, by length."""
from pathlib import Path
import sys,statistics
sys.path.insert(0,'scripts/perf')
import native_report as nr
d=Path(__file__).resolve().parent
for name in ('s1','s2b'):
    if not (d/(name+'-ordinary.report')).is_file():continue
    plan={}
    control=nr.read(d/'aa-ordinary.tsv',plan=plan)
    data=nr.read(d/(name+'-ordinary.tsv'),plan=plan)
    drift=nr.drift(control)
    print(name)
    for api in ('is_match','find','find_all_into','match_ids_into'):
        print(api)
        for shape in ('short','medium','long'):
            out=[]
            for family in ('topics','choices','exceptions','localized'):
                subset={k:v for k,v in data.items() if k.endswith(f'-{shape}-{family}/{api}')}
                n,c,cpu,wall,l,h=nr.summarize(subset,drift)
                assert n==6
                out.append(f'{family} {cpu:+.1%} / {wall:+.1%} ({l}L {h}H)')
            print(shape,' '.join(out))
