"""Put the swapped worker pair back in candidate-over-base order for aggregation."""
from summary import read, n
from pathlib import Path
import sys
root = Path(__file__).resolve().parent
sys.path.insert(0,str(root.parent/'broad'))
def compare(panel):
    control={}
    base=root.parent/'broad/runs'
    aa=n.read(base/(panel+'-aa.tsv'),plan=control)
    old=n.read(base/(panel+'-ends10.tsv'),plan=control)
    rev,baseline,noise=read(panel,'joint9')
    active=lambda key: 'natural-other' not in panel or '-long-' in key
    assert {k for k in old if active(k)}==set(rev)
    regular={k:old[k] for k in rev}
    # Reverse logs report joint9/ends10. Negating each pair log recovers ends10/joint9.
    swapped={k:[(-a,-b) for a,b in v] for k,v in rev.items()}
    def present(label,f):
        original={k:regular[k] for k in rev if f(k)}
        reverse={k:v for k,v in swapped.items() if k in original}
        if not original:return
        f,c,a,b,lo,hi=n.summarize(original,n.drift(aa))
        _,_,x,y,rl,rh=n.summarize(reverse,noise)
        print(panel,label,c,*(f'{v:+.2%}' for v in (a,b,x,y)),lo,hi,rl,rh)
    present('whole',lambda k:True)
    if 'natural-other' in panel:
        present('tail',lambda k:'-tail' in k)
        present('other',lambda k:'-tail' not in k)
        for language in ('he','ar'):
            present(language,lambda k:k.startswith('external/'+language+'-'))
    elif 'unseen' in panel:
        for width in ('short','medium','long'):
            present(width,lambda k:f'-{width}-' in k)
print('panel part cells originalCPU originalWall swappedCPU swappedWall originalLower originalHigher swappedLower swappedHigher')
for p in ['natural-other','natural-other-batch','unseen','unseen-batch','shift-short']:
    compare(p)
