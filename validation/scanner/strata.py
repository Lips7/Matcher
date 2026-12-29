from summary import report
groups=['novel-s novel-b novel-hold-s novel-hold-b','natural-cjk natural-other natural-cjk-batch natural-other-batch','rules-eval language-s language-b','unseen unseen-batch','held-git held-gtk held-pyo held-vim held-jni']
labels=['mixed case','natural','ordinary','words','prose']
for variant in ['combined11']:
    print(variant,'fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest CPU per unit')
    for label,panel in zip(labels,groups): report(label,panel,variant)
    for label,panel in [('expressions',' '.join(groups[:3])),('case',groups[0])]:
        report(label,panel,variant)
        for width in ['short','medium','long']:
            report(label+' '+width,panel,variant,select=lambda k:f'-{width}-' in k)
        for api in ['find','find_all','match_ids','is_match']:
            report(label+' '+api,panel,variant,select=lambda k:k.split('/')[-1].removeprefix('batch_').removesuffix('_into')==api)
for variant in ['uniform11','walk11']:
    parts=['natural-cjk natural-other natural-cjk-batch natural-other-batch','language-s language-b','unseen unseen-batch']
    for name,group in zip(['natural','added','unseen'],parts):
        report(variant+' '+name,group,variant)
        for width in ['short','medium','long']:
            report(variant+' '+width,group,variant,select=lambda k:f'-{width}-' in k)
        for api in ['find','find_all','match_ids','is_match']:
            report(variant+' '+api,group,variant,select=lambda k:k.split('/')[-1].removeprefix('batch_').removesuffix('_into')==api)
