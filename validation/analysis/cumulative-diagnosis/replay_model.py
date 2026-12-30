"""Count state advances from an abstract dense four-lane end stream. No text or matcher used."""
from pathlib import Path

def count(n, max_len, columns, stop, cap):
    # start=0, one-based offsets as in the owning callback. For a possible
    # spill delivered at the same step as the stopping end, lane zero wins.
    overlap=max_len-1
    stride=(n-overlap)//4
    width=n-3*stride
    steps=[width-stride+i+1 for i in range(columns)]
    assert columns <= stride and stop<=n+1
    spill=steps[cap] if columns>cap else None
    if stop <= width and (spill is None or stop <= spill):
        return 4*stop,0,sum(s<stop for s in steps)
    if spill is not None:
        return 4*spill,min(overlap,spill)+min(stop,n)-spill,cap
    return 4*width,0,columns

out=Path(__file__).with_name('model.tsv')
with out.open('w') as f:
    print('bytes','maxLen','laterColumns','stopEnd','limit','parallelAdvances','serialAdvances','totalAdvances','columnWrites',sep='\t',file=f)
    for n in (1024,4096):
        stride=(n-2)//4
        width=n-3*stride
        for cols in (8,9,stride):
            for stop in (1,13,14,64,width,width+1,n+1):
                for cap in (8,341):
                    p,s,c=count(n,3,cols,stop,cap)
                    print(n,3,cols,'none' if stop>n else stop,cap,p,s,p+s,c,sep='\t',file=f)
