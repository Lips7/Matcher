"""Report all individual A/A flags selected for longer fresh-worker retiming."""
import math
from pathlib import Path
from statistics import median
import native_report as n
root = Path(__file__).resolve().parent
control = {}
observed = {}
initial = {}
panel_noise = {}
for panel in ('fresh','confirm','hold','rules-extra'):
    layout = {}
    a,b = (n.read(root/'runs'/f'{panel}-{side}.tsv',plan=layout) for side in ('aa','bounded'))
    selected = {k for k,v in b.items() if n.direction(v,n.drift(a)) > 0}
    layout = {}
    ra,rb = (n.read(root/'runs'/f'{panel}-recheck-{side}.tsv',plan=layout) for side in ('aa','bounded'))
    assert set(rb) == selected and not set(rb).intersection(observed)
    panel_noise.update({k:n.drift(ra) for k in ra})
    control.update(ra)
    observed.update(rb)
    initial.update({k:b[k] for k in rb})
noise = n.drift(control)
print("Pooled recheck A/A log-drift thresholds", *(f"{math.expm1(d):.2%}" for d in noise))
print("cell\tinitialCPU\tinitialWall\tretestCPU\tretestWall\tpanel-slower\tpooled-slower")
for k,v in sorted(observed.items()):
    changes = [math.expm1(median(x)) for measurements in (initial[k],v) for x in zip(*measurements)]
    print(k,*(f"{val:+.2%}" for val in changes), n.direction(v,panel_noise[k])>0, n.direction(v,noise)>0, sep="\t")
