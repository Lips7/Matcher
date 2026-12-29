"""Test the scalar sharing hypothesis on active and inactive dictionary sizes."""
from summary import root,report
vs=['offset8','blend9','retire9'] if root.name=='trial' else ['joint9','adjacent9']
for v in vs:
    print(v)
    for family in ['zh','ja','ko']:
        for tier in ['128','512','2048']:
            report(family+tier,'natural-cjk natural-cjk-batch',v,select=lambda key:key.startswith('external/'+family+'-') and tier+'/' in key)
    for width in ('short','medium','long'):
        report(width,'natural-cjk natural-cjk-batch',v,select=lambda key:f'-{width}-' in key)
