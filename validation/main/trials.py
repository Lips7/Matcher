"""Within-stage comparisons. Baselines differ between stages as listed in results/labels."""
from summary import report,root
from collections import defaultdict
print('panel               mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit')
for row in (root/'results/labels').read_text().splitlines():
    cpu,group,v,a,b,*rest=row.split()
    if v=='aa' or (v in ('final','head','isolated') and a=='cont-admit' and not group.endswith(('-check','-repeat','-long'))):continue
    print(a,b,group)
    report(v,group,v)
