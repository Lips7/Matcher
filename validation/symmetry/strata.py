"""Equal-input and baseline-cost results. Keep distinct counterfactuals separate."""
from summary import report
from pathlib import Path
panels=Path(__file__).resolve().parent.name
def run(variant,group,parts=()):
    print(variant,group)
    report('all',group,variant)
    for tag in parts:report(tag,group,variant,select=lambda key,t=tag:'-'+t in key or '/'+t+'-' in key)
print('stratum             mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit')
if panels=='symmetry':
    for v,p in [('symavx','vector-first vector-all'),('avxproof','vector-first-recheck vector-all')]:
        run(v,p,['terms24','terms64','terms96','terms128','short','medium','long'])
    for g in ['outside-first','outside-all','outside-first outside-all']:
        run('avxproof',g,['raw16','and32','veto64','mixed96','top97','short48','short-','medium-','long-'])
elif panels=='fold':
    for variant in ['bitmap7','triples7']:
        run(variant,'natural-cjk natural-cjk-batch',['ja','zh','ko','short','medium','long'])
        run(variant,'natural-other',['ar','hi','he','el','ru'])
        for panel in ('novel-s','rules-eval','shift-medium','real-channels'): run(variant,panel)
    run('scope7','natural-other-recheck natural-other-batch',['ar','he','hi','el','ru','short','medium','long'])
    for panel in ('context-first','context-all'): run('scope7',panel,['local','latin','away','ascii','mapped'])
    for panel in ('novel-s-recheck','rules-eval-recheck','natural-cjk','shift-medium'): run('scope7',panel)
elif panels=='lighter':
    for panel in ('unseen unseen-batch','natural-cjk','core-channels','core-eval-probe','real-channels','real-eval-real-probe'): run('late7',panel)
    for panel in ('real-channels-recheck real-eval-real-probe-recheck real-eval-real-batch','core-channels-recheck core-eval-probe','fresh-eval confirm-eval hold-eval'):
        run('lit7',panel,['common','rare','mid','short','medium','long'] if panel.startswith('real-') else [])
elif panels=='phase':
    for panel in ('context-first','context-all'):run('gate7',panel,['local','latin','away','ascii','mapped'])
    run('gate7','natural-other natural-other-batch',['ar','he','hi','el','ru','short','medium','long'])
    for group,parts in [('natural-cjk natural-cjk-batch',['ja','zh','ko']),('real-eval-real real-eval-real-batch',['common','mid','rare']),('fresh-eval confirm-eval hold-eval',[]),('core-channels core-eval-probe',[]),('rules-eval',[])]:
        run('combined7',group,parts)
