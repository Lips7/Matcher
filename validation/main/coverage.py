"""Summarize disjoint rules by family. Repeated measurements never increase their weights."""
from summary import root, report
from collections import defaultdict
import sys
labels=defaultdict(set)
for line in (root/'results/labels').read_text().splitlines():
    _,panel,v,*_=line.split()
    if v!='aa' and (root/'results'/f'{panel}-{v}.txt').is_file():
        labels[v].add(panel)
print('label               mode   fix APIs    gCPU   gWall    unit   uWall  replay   rWall   -   +   top largest baseline CPU contributor per unit')
groups=(root/'blend/panels.tsv').read_text().splitlines()
family={k:v for k,v in (row.split() for row in groups)}
for v in sys.argv[1:] or sorted(labels):
    print(v)
    def subset(label,names,cond=lambda k:True):
        panels=names.split()
        if all(x in labels[v] for x in panels):
            report(label,names,v,select=cond)
    for name,panels in [('short','rules-eval-short hold-eval-short fresh-eval-short confirm-eval-short'),('other','natural-other-short natural-cjk-short'),('mixed','blend-find blend-is_match blend-find_all_into blend-match_ids_into')]:
        subset(name,panels)
        if name=='mixed':
            for group in ('natural','novel','other'):
                subset(name+' '+group,panels,lambda k: (lambda n: (n.startswith(group) if group!='other' else not n.startswith(('natural','novel'))))(family[k.split('/')[1]]))
    for name,panel in [('blind','blind-ids blind-batch'),('scale','scale-ids scale-batch'),('ID union','blind-ids blind-batch scale-ids scale-batch'),('share','share-ids share-batch'),('All ID','blind-ids blind-batch scale-ids scale-batch share-ids share-batch'),('other','blind-all blind-bool')]:
        subset(name,panel)
        if name in ('blind','scale'):
            for sub,needle in [('small',('-small/','-moderate/','16/','56/')),('large',('128/','-distributed/','-popular/'))]:
                subset(name+' '+sub,panel,lambda k:any(x in k for x in needle))
    for panel in ('cooccur-guard','cooccur-guard-b'):
        subset(panel,panel,lambda k:'match_ids' in k)
    for group in ('large-ids large-batch','large-bool','large-find','large-all','blend-match_ids_into','blend-is_match','blend-find','blend-find_all_into','cooccur cooccur-b','cooccur-bool','cooccur-list','cooccur-batch'):
        subset(group.split()[0],group)
