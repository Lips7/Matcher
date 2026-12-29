"""Separate disjoint panels from targeted retests and algorithm comparisons."""
from summary import panels,report,root
from collections import defaultdict
print("panel               mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit")
jobs=defaultdict(list)
for row in (root/'results/labels').read_text().splitlines():
    cpu,p,v,*rest=row.split()
    if v!='aa':
        jobs[v].append(p)
for v in ('combined','aligned','proofs','release'):
    expr = ' '.join(panels[k] for k in ['mixed expressions','mixed western','ordinary','extra languages','case variety'])
    if not set(expr.split()).issubset(jobs[v]):continue
    print(v)
    report('expressions',expr,v)
    for size in ('short','medium','long'):
        report('  '+size,expr,v,select=lambda key:f'-{size}-' in key)
    for key in ('is_match','find','find_all','match_ids'):
        report('  '+key,expr,v,select=lambda k:k.rsplit('/',1)[1].removeprefix('batch_').removesuffix('_into')==key)
    for g,ps in panels.items():
        if set(ps.split()).issubset(jobs[v]):report(g,ps,v)
for v,groups in jobs.items():
    print('Individual panels for',v)
    for g in sorted(groups):
        report(g,g,v)
        if g=='gaps':
            for n in [96,128,160,192,224,256,320]:
                report('  '+str(n),g,v,select=lambda k:f'-{n}-' in k)
        if g=='vocab-pilot':
            for n in ['head256','tail256','head2048','tail2048']:
                for size in ['short','medium','long']:
                    report(size+' '+n,g,v,select=lambda k:f'-{size}-{n}/' in k)
