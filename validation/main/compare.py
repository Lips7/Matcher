from summary import report,root,panels
print('panel               mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit')
for v in ['head','capacity','final','isolated']:
    report(v+' western',panels['mixed western'],v)
    report(v+' ordinary','rules-eval',v)
    for family in ['mixed','mixed-small']:
        report(v+' '+family,panels['mixed western'],v,select=lambda key:key.rsplit('/',1)[0].endswith('-long-'+family))
for v in ['head','long','final','isolated']:
    report(v+' long vs base','hold-eval-long fresh-eval-long confirm-eval-long',v)
for v in ('final','isolated'):
    report(v+' long check','hold-eval-check fresh-eval-check confirm-eval-check',v)
report('medium vs head','novel-s-full novel-hold-s-full novel-b-full novel-hold-b-full','buffer')
report('stratified vs head','novel-s-wide novel-b-wide','majority')
report('split vs final','hold-eval-isolated fresh-eval-isolated confirm-eval-isolated','isolated')
report('split vs final','rules-eval-isolated','isolated')
report('split vs final','core-eval-isolated','isolated')
report('split vs final','novel-hold-s-isolated natural-cjk-isolated natural-other-isolated language-s-isolated','isolated')
for lang in ['hi','ko','ja']:
    report('medium '+lang,'natural-other-mediumconfirm natural-cjk-mediumconfirm','isolated',select=lambda k:k.startswith('external/'+lang+'-'))
