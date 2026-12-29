"""Separate comparable contracts, artificial controls and dictionary sizes."""
from summary import report,root,read
from collections import defaultdict
from statistics import mean
from math import expm1
from check import changes

m=defaultdict(list)
for row in (root/'results/labels').read_text().splitlines():
    _,p,v,*_=row.split()
    if v!='aa' and (root/'results'/f'{p}-{v}.txt').is_file():m[v].append(p)
print('label               mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit')
for v,cases in sorted(m.items()):
    print(v)
    def family(label,names,pred=lambda k:True):
        panels=' '.join(case for case in names.split() if case in cases)
        if panels:report(label,panels,v,select=pred)
    family('ordinary','rules-eval hold-eval fresh-eval confirm-eval')
    family('guarded mixtures','natural-other natural-cjk novel-hold-s')
    for name,panels in [('cooccur','cooccur cooccur-bool cooccur-list cooccur-guard cooccur-b cooccur-batch cooccur-guard-b'),('raw','separate separate-check'),('sizes','scale-find scale-others')]:
        family(name,panels)
        for api in ['find','is_match','match_ids','find_all']:
            family(name+' '+api,panels,lambda k:k.split('/')[-1].removeprefix('batch_').removesuffix('_into')==api)
        for group in (['small','moderate','popular','distributed'] if name=='sizes' else ['counts','except','pairs','blended']):
            family(name+' '+group,panels,lambda k:f'-{group}/' in k)
            if name!='raw':
                family('  bool '+group,panels,lambda k:f'-{group}/' in k and k.endswith('is_match'))
                family('  find '+group,panels,lambda k:f'-{group}/' in k and k.endswith('find'))
    for size in ['short','medium','long']:
        family('ordinary '+size,'rules-eval hold-eval fresh-eval confirm-eval',lambda k:f'-{size}-' in k)
        family('guarded '+size,'natural-other natural-cjk novel-hold-s',lambda k:f'-{size}-' in k)
        family('all first '+size,' '.join(x for x in cases if x.endswith('-first')),lambda k:f'-{size}-' in k)
    for case in ['structural','structural-other']:
        if case not in cases:continue
        costs=defaultdict(list)
        for k,pairs in read(case,v)[0].items():
            costs[k.split('/')[1].split('-')[-1].rstrip('0123456789')].append(changes(pairs)[0])
        print(case,' '.join(f'{g} {expm1(mean(xs)):+.1%}' for g,xs in sorted(costs.items())))
