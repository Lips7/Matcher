"""Put the swapped worker pair back in candidate-over-base order for aggregation."""
from summary import read, n
from pathlib import Path
import sys
root = Path(__file__).resolve().parent

def compare(panel):
    control={}
    base=root.parent/('probe' if panel.startswith(('novel','natural')) else 'exposure')/'runs'
    aa=n.read(base/(panel+'-aa.tsv'),plan=control)
    old=n.read(base/(panel+'-views11.tsv'),plan=control)
    rev,baseline,noise=read(panel,'ends10')
    active=lambda key: 'natural-other' not in panel or '-long-' in key
    assert {k for k in old if active(k)}==set(rev)
    regular={k:old[k] for k in rev}
    # Reverse logs report ends10/views11. Negating each pair log recovers views11/ends10.
    swapped={k:[(-a,-b) for a,b in v] for k,v in rev.items()}
    def present(label,f):
        original={k:regular[k] for k in rev if f(k)}
        reverse={k:v for k,v in swapped.items() if k in original}
        if not original:return
        f,c,a,b,lo,hi=n.summarize(original,n.drift(aa))
        _,_,x,y,rl,rh=n.summarize(reverse,noise)
        print(panel,label,c,*(f'{v:+.2%}' for v in (a,b,x,y)),lo,hi,rl,rh)
    present('whole',lambda k:True)
    for width in ('short','medium','long'):
        present(width,lambda k:f'-{width}-' in k)
    for api in ('is_match','find','match_ids','find_all'):
        present(api,lambda k:k.rsplit('/',1)[1].removeprefix('batch_').removesuffix('_into')==api)
    if panel.startswith('natural'):
        for language in ('ja','zh','ko'):
            present(language,lambda k:k.startswith('external/'+language+'-'))
    if panel.startswith('novel'):
        present('outside-de',lambda k:not k.startswith('external/de-'))
print('panel part cells originalCPU originalWall swappedCPU swappedWall originalLower originalHigher swappedLower swappedHigher')
for p in sorted((root/'plans').glob('*.txt')):
    compare(p.stem)
