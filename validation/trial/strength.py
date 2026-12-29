"""Check whether excluding any one language family flips either cost measure."""
from summary import read,panels,n
import math,statistics
def analyze(variant,name,sets):
    bymode={'single':{},'batch':{}}
    for panel in sets.split():
        samples,base,_=read(panel,variant)
        for k,v in samples.items():
            mode='batch' if k.rsplit('/',1)[1].startswith('batch_') else 'single'
            group=k.split('/')[1].split('-')[0]
            if k.startswith('external/ctx-'):group=k.split('/')[1].split('-')[1]
            assert k not in bymode[mode]
            bymode[mode][k]=(v,base[k],group)
    for mode,cells in bymode.items():
        if not cells:continue
        omit=sorted(set(group for _,_,group in cells.values()))
        scores={}
        for group in [None,*omit]:
            sample={k:c[0] for k,c in cells.items() if c[2]!=group}
            base={k:c[1] for k,c in cells.items() if c[2]!=group}
            f,c,cpu,wall,*_=n.summarize(sample,(0,0))
            unit,uwall,*_=n.cost_mix(sample,base,replay=False)
            scores[group]=cpu,wall,unit,uwall
        print(variant,name,mode,len(omit),'groups',len(cells),'cells')
        for index,label in enumerate(('cpu','wall','unit','uWall')):
            lo,hi=(fun(omit,key=lambda g:scores[g][index]) for fun in (min,max))
            print(f'{label:5} all {scores[None][index]:+.2%} leave-out {lo} {scores[lo][index]:+.2%} .. {hi} {scores[hi][index]:+.2%}')
if __name__=='__main__':
    from summary import root
    if root.name=='scope':
        analyze('clear8','natural','natural-other natural-other-batch')
        analyze('clear8','context','context-first context-all')
    elif root.name=='pilot':
        for v in ['case8','retire8','count8','edges8']:analyze(v,'case',panels['case variety'])
    else:
        for name,sets in [('expressions',' '.join(panels[x] for x in ['mixed expressions','mixed western','ordinary','extra languages','case variety'])),('words','unseen unseen-batch'),('shift','shift-short shift-medium shift-batch')]:
            analyze('blend9',name,sets)
