"""Summarize existing eight-stage samples by eligibility and text context."""
from collections import defaultdict
from pathlib import Path
import sys, os
sys.dont_write_bytecode=True
sys.path.insert(0,str(Path(os.environ.get('MATCHER_REPO','/workspace/Matcher'))/'scripts/perf'))
import native_report as nr
here=Path(__file__).resolve().parent
for panel in ('natural-other','natural-other-batch','context-first','context-all'):
    layout={}
    base={}
    control=nr.read(here/'final'/f'runs/{panel}-aa.tsv',plan=layout)
    cells=nr.read(here/'final'/f'runs/{panel}-clear8.tsv',plan=layout,baselines=base)
    noise=nr.drift(control)
    groups=defaultdict(dict)
    for k,v in cells.items():
        _,name,api=k.split('/')
        groups['all'][k]=v
        if panel.startswith('context-'):
            label=name.split('-')[3]
        else:
            lang,band,rank=name.split('-')
            if lang in ('ar','he','hi'):
                label='stable-'+band
                if band!='long' and not (band=='medium' and api.endswith('is_match')):
                    groups['opportunity'][k]=v
            else:label='other'
        groups[label][k]=v
    print('panel group fixtures cells geometricCPU geometricWall unitCPU unitWall up down')
    for name,sample in sorted(groups.items()):
        f,n,c,w,lo,hi=nr.summarize(sample,noise)
        doc_c,doc_w,*_=nr.cost_mix(sample,base,replay=False)
        print(panel,name,f,n,*(f'{z:+.2%}' for z in (c,w,doc_c,doc_w)),hi,lo)
