import csv,math,sys,statistics as st
from pathlib import Path
from collections import defaultdict
import native_report as n
def emit(name,cells,noise):
    if not cells:return
    count, size,c,w,f,h=n.summarize(cells,noise)
    vals=sorted(st.median(x[0] for x in pairs) for pairs in cells.values())
    print(name,count,size,f"{c:+.2%}",f"{w:+.2%}",f,h,size-f-h,f"{math.expm1(st.median(vals)):+.2%}",f"{math.expm1(vals[math.ceil(len(vals)*.9)-1]):+.2%}")
if __name__ == "__main__":
    plan={}
    samples=Path(sys.argv[1])
    noise=n.drift(n.read(Path(sys.argv[2]),plan=plan))
    cells=n.read(samples,plan=plan)
    print("control", *[f"{math.expm1(x):.2%}" for x in noise])
    print("name cases cells CPU wall lower higher other median p90")
    emit("all",cells,noise)
    for classify in [lambda s:s.split('/')[0], lambda s:s.split('/')[-1].partition('@')[0], lambda s:s.partition('@')[2].partition(':')[0],lambda s:s.split('/')[1].split('-',2)[2] if s.startswith('external/') else '']:
        for k in sorted(set(map(classify,cells))):
            if k:emit(k, {s:v for s,v in cells.items() if classify(s)==k},noise)
