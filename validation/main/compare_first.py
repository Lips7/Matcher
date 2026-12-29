"""Check independent earliest-match replays and the two routing experiments."""
from summary import report,root
import sys
for group in ['unseen-earliest','vocab-route','vocab-layout']:
    print(group)
    for v in ('proofs','release','signal','mask','refine','inline','direct'):
        if not (root/'results'/f'{group}-{v}.txt').exists():
            continue
        report(v,group,v)
        if group.startswith('vocab'):
            wanted=set((root/'plans/vocab-route.txt').read_text().splitlines())
            for key in ('head','tail'):
                report(v+' '+key,group,v,select=lambda k:k in wanted and key in k)
    print()
