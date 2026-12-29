"""Disjoint workload definitions, with one vote per fixture and two cost models."""
from summary import panels,report
import sys
variant=sys.argv[1] if len(sys.argv)>1 else 'isolated'
expressions = ' '.join(panels[n] for n in ['mixed expressions','mixed western','ordinary','extra languages','case variety'])
print('panel               mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit')
report('expressions',expressions,variant)
for length in ('short','medium','long'):
    report('expressions '+length,expressions,variant,select=lambda key:'-'+length+'-' in key)
for kind in ['is_match','find','match_ids','find_all']:
    report(kind,expressions,variant,select=lambda key:key.rsplit('/',1)[1].removeprefix('batch_').removesuffix('_into')==kind)
for cohort in ['mixed western','mixed expressions','ordinary','extra languages','case variety']:
    for length in ('short','medium','long'):
        report(cohort[:12]+' '+length,panels[cohort],variant,select=lambda key:'-'+length+'-' in key)
for tag in ('mixed','mixed-small'):
    report('western '+tag,panels['mixed western'],variant,select=lambda k:k.rsplit('/',1)[0].endswith('-long-'+tag))
report('western retest','hold-eval-long confirm-eval-long fresh-eval-long',variant)
report('ordinary retest','rules-eval-long',variant)
