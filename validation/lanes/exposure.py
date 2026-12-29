"""Summaries across the two witness APIs on mixed ranks; count each fixture once."""
from pathlib import Path
import sys
e=Path(__file__).resolve().parent
import os
search=[Path(os.environ.get('MATCHER_REPO', '.')),e/'tree',*e.parents,Path('/workspace/Matcher')]
repo=next(root for root in search if (root/'scripts/perf/native_report.py').is_file())
sys.path.insert(0,str(repo/'scripts/perf'))
import native_report as nr
for label in sys.argv[1:]:
    layout={}
    control=nr.read(e/'aa-cross.tsv',plan=layout)
    data=nr.read(e/f'{label}-cross.tsv',plan=layout)
    noise=nr.drift(control)
    for match in ('positive','veto','head','mid','tail','short','medium','long'):
        subset={k:v for k,v in data.items() if match in k}
        n,k,cpu,wall,l,h=nr.summarize(subset,noise)
        print(label,match,n,k,f'{cpu:+.2%}',f'{wall:+.2%}',l,h)
