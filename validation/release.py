"""Report the integrated endpoint by contract, family and shape, including sensitivity."""
import math,statistics as stats
from collections import defaultdict
from check import changes,emit,load,report,root
import sys

candidate=sys.argv[1] if len(sys.argv)>1 else 'char-tail'
def primary(title,panels):
    report(title,[(p,candidate,'aa') for p in panels],True,True)
    by=defaultdict(list)
    for p in panels:
        cells,d=load(p,candidate)
        print(p,'control p90', *[f'{math.expm1(x):.2%}' for x in d])
        for cell,pairs in cells.items():
            suite,case,api=cell.partition('@')[0].split('/')
            mode='batch' if api.startswith('batch_') else 'build' if api=='build' else 'single'
            if api in ['find_any','find_all','match_ids']: continue
            if suite=='external':
                lang,size,family=case.split('-',2)
                family=family.split('-')[0]
            else:family=suite
            by[mode].append((cell,pairs,d,family))
    for mode,values in sorted(by.items()):
        print(mode,'deduplicated API sensitivity, all rows and leaving one family out')
        for family in ['']+sorted({r[-1] for r in values}):
            emit('drop '+family if family else 'all', [r[:3] for r in values if r[-1]!=family])
primary('Built-in panels',['singles','batch'])
primary('Six-language panels',['fresh','fresh-more','confirm','confirm-more'])
primary('Held languages',['hold-single','hold-batch','hold-build'])
primary('Rule distribution',['rules-ordinary'])
primary('Dense scripts',['scripts'])
primary('Diagnostic matrix',['matrix-direct'])

primary('Additional languages',['unseen'])
