"""Compare like-for-like result contracts. Group repeated documents only within their original experiment."""
from summary import root,report
from collections import defaultdict,Counter
from pathlib import Path
import sys
labels=defaultdict(set)
for row in (root/'results/labels').read_text().splitlines():
    c,p,v,*_=row.split()
    if v!='aa' and (root/'results'/f'{p}-{v}.txt').exists():labels[v].add(p)
print('panel               mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit')
medium=['natural-other-normal','natural-cjk-normal','novel-s-normal','novel-hold-s-normal','rules-eval-normal','fresh-eval-normal','confirm-eval-normal','hold-eval-normal','language-s-normal']
short=["blend-find","blend-find_all_into","blend-match_ids_into","blend-is_match"]
for v in sys.argv[1:] or sorted(labels):
    print(v)
    def group(title, panels, select=lambda k:True):
        if set(panels)<=labels[v]:
            report(title,' '.join(panels),v,select=select)
    sets=[['scale-find','scale-all'],['blind-first','blind-all'],short[:2],['large-find','large-all']]
    if 'scale-find' in labels[v] or 'blind-first' in labels[v]:
        for s in sets: group(s[0].split('-')[0],s)
        for i,name in enumerate(('first','all')):
            group(name,[s[i] for s in sets])
        group('positions',[p for s in sets for p in s])
        group('positions batch',[f'{panel}-batch-{api}' for panel in ('scale','blind') for api in ('first','all')])
    if "natural-cjk-normal" in labels[v] or 'rules-eval-normal' in labels[v]:
        keys=[short[0],"blend-keys-all",*short[2:]]
        for size,panels in [("short",keys),('medium',medium)]:
            group(size,panels)
            for api in ('find','find_all_into','match_ids_into','is_match'):
                group(size+' '+api,panels,lambda k:k.endswith('/'+api))
        group('natural',medium[:2])
        group('novel',medium[2:4])
        group('ordinary',medium[4:8])
