"""Results for eligible and larger dictionaries and original batch contracts."""
from summary import report,root
v=dict(quads='quad9',ends='ends9',integration='joint9',trial='blend9',current='joint9',expanded='proof8')[root.name]
if root.name not in ('expanded','current'):
    for family in ('small','ordinary'):
        for width in ('short','medium','long'):
            def keep(k):
                return f'-{width}-' in k and ('-small/' in k)==(family=='small')
            report(family+' '+width,'fresh-eval confirm-eval hold-eval',v,select=keep)
if root.name in ('quads','ends','expanded','current'):
    for family in ('small','ordinary'):
        group='fresh-batch confirm-batch hold-batch'
        for width in ('short','medium','long'):
            def keep(k):
                return f'-{width}-' in k and ('-small/' in k)==(family=='small') and not k.endswith('/batch_is_match')
            report('original '+family,group,v,select=keep)
            for g in group.split():
                report(g+' '+width,g,v,select=keep)
if root.name in ('quads','ends'):
    for family in ('terms24','terms64','terms96','terms128','raw16','and32','veto64','mixed96','top97','short48'):
        group=('vector-first vector-all' if family.startswith('terms') else 'outside-first outside-all')
        report(family,group,v,select=lambda k:family+'/' in k)
