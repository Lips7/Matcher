"""Separate overlapping fixture names; collapse method aliases within a fixture."""
from summary import report,panels
from pathlib import Path
print('panel               mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit')
all_expr=' '.join(panels[x] for x in ['mixed expressions','mixed western','ordinary','extra languages','case variety'])
for variant in ['guard6','stack6']:
    print(variant)
    for name,collection in [('expressions',all_expr),('words',panels['unseen words']), ('crossed','shift-short shift-medium shift-batch')]:
        print(name)
        def show(label,f=lambda k:True):
            report(label,collection,variant,select=f)
        show('whole suite')
        for length in (('short','medium') if name=='crossed' else ('short','medium','long')):
            show(length,lambda k:f'-{length}-' in k)
        for api in ('find','is_match','find_all','match_ids'):
            show(api,lambda k:k.split('/')[-1].removeprefix('batch_').removesuffix('_into')==api)
        if name=='words':
            for tier in ('rank0n192','rank512n1024'):
                show(tier,lambda k:tier in k)
