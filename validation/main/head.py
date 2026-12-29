"""Direct comparisons of 17cd04b with the start of the study."""
from summary import report
print('panel               mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit')
for label,p in [
    ('mixed expressions','natural-other natural-cjk natural-other-batch natural-cjk-batch'),
    ('mixed western','hold-eval confirm-eval fresh-eval'),
    ('ordinary','rules-eval-verify'),
    ('literals','vocab-pilot vocab-further vocab-bg-verify vocab-bf-verify vocab-build'),
    ('other languages','unseen unseen-batch unseen-build'),
    ('mixed scripts','diverse'),
    ('different script','diverse-away'),
    ('built-ins','core-eval core-eval-batch'),
    ('ASCII no hits','ascii-control'),
    ('case kept','novel-base'),
    ('new languages','language-base'),
]:
    report(label,p,'admit')
report('without dense','core-eval core-eval-batch','admit',{'mixed-rules/8192-t25-dense'})
print('\nIncremental, baseline d23bf91')
for v,tail in [('admit',''),('clean','-cleaned')]:
    for p in ['natural-messages','novel-messages','language-messages']:
        report(v+' '+p.split('-')[0],p+tail,v)
for p in ('unseen','vocab','tier','core','real'):
    report('buffer '+p,p+'-channels','channels')
