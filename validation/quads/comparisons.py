"""Per-change paired CPU and wall costs. Separate workloads with overlapping names."""
from summary import root,report,read

from collections import defaultdict

groups=defaultdict(list)
for row in (root/'results/labels').read_text().splitlines():
    cpu,case,build,a,b,*rest=row.split()
    if build!='aa' and (root/'results'/f'{case}-{build}.txt').is_file():
        groups[build].append(case)

print('panel               mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit')
for v,items in sorted(groups.items()):
    print('Worker',v)
    for g in sorted(items):
        report(g,g,v)
        if g=='ranges':
            for length in ['320','640','1280','2560','4096']:
                report('  '+length,g,v,select=lambda k:f'-{length}-' in k)
                for family in ['-tail','-head','-case','-topics','-choices']:
                    report('    '+family[1:],g,v,select=lambda k:f'-{length}-' in k and family in k)
        if g.startswith('unseen'):
            for api in ('find','is_match','match_ids','find_all'):
                report('  '+api,g,v,select=lambda k:k.split('/')[-1].removeprefix('batch_').removesuffix('_into')==api)
        if g=='natural-retest':
            for tag in ['head','tail']:
                report('  '+tag,g,v,select=lambda k:tag in k)
            for name in sorted({k.split('/')[1].split('-')[0] for k in read(g,v)[0]}):
                report('  '+name,g,v,select=lambda k:k.startswith(f'external/{name}-'))
    firsts=[p for p in items if p.endswith('-first')]
    if firsts:
        for length in ['short','medium','long']:
            report('find '+length,' '.join(firsts),v,select=lambda k:f'-{length}-' in k)
    if 'unseen' in items and 'unseen-batch' in items:
        for api in ('find','is_match','match_ids','find_all'):
            report('words '+api,'unseen unseen-batch',v,select=lambda k:k.split('/')[-1].removeprefix('batch_').removesuffix('_into')==api)
