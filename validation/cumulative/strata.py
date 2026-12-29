"""Full western batch coverage and disjoint method comparisons."""
from summary import report,panels
v='ends10'
western='fresh-batch confirm-batch hold-batch'
all_expr=' '.join(panels[x] for x in ['mixed expressions','mixed western','ordinary','extra languages','case variety'])
for label, collection in [('legacy mix',all_expr),('expanded west',western),('held','held-git held-gtk held-vim held-pyo held-jni'),('shift','shift-short shift-medium shift-batch')]:
    report(label,collection,v)
    if label!='held':
        for width in ['short','medium','long']:
            report(label+' '+width,collection,v,select=lambda k:f'-{width}-' in k)
    for api in ['find','is_match','match_ids','find_all']:
        report(label+' '+api,collection,v,select=lambda k:k.rsplit('/',1)[-1].removeprefix('batch_').removesuffix('_into')==api)
