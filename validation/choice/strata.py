from summary import report
groups=['novel-s novel-b novel-hold-s novel-hold-b','natural-cjk natural-other natural-cjk-batch natural-other-batch','rules-eval language-s language-b','unseen unseen-batch','held-git held-gtk held-pyo held-vim held-jni']
labels=['mixed case','natural','ordinary','words','prose']
for variant in ['adaptive11']:
    print(variant,'fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest CPU per unit')
    for label,panel in zip(labels,groups): report(label,panel,variant)
    for label,panel in [('expressions',' '.join(groups[:3])),('case',groups[0])]:
        report(label,panel,variant)
        for width in ['short','medium','long']:
            report(label+' '+width,panel,variant,select=lambda k:f'-{width}-' in k)
        for api in ['find','find_all','match_ids','is_match']:
            report(label+' '+api,panel,variant,select=lambda k:k.split('/')[-1].removeprefix('batch_').removesuffix('_into')==api)
west='fresh-eval hold-eval confirm-eval'
for variant in ('adaptive11',):
    print(variant)
    for label,panels in [('western',west),('west batch',west.replace('eval','batch')),('rules','rules-batch'),('shift','shift-short shift-medium shift-batch'),('context','context-first context-all')]:
        report(label,panels,variant)
        for width in ('short','medium','long'):
            report(label+' '+width,panels,variant,select=lambda k:f'-{width}-' in k)
panels='books-fr books-de books-es'
for v in ('adaptive11',):
    print(v)
    report('all',panels,v)
    for p in panels.split():
        report(p,p,v)
        report('without '+p,' '.join(n for n in panels.split() if n!=p),v)
    for s in ['-short-','-medium-','-long-','-r24/','-r128/','-r512/']:
        report(s,panels,v,select=lambda k:s in k)
    for api in ('find','find_all','is_match','match_ids'):
        report(api,panels,v,select=lambda k:k.rsplit('/',1)[1].removeprefix('batch_').removesuffix('_into')==api)
