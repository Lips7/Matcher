"""Model bounded ordered columns against the recorded, traced document set."""
from collections import defaultdict
from pathlib import Path
import contextlib, io
with contextlib.redirect_stdout(io.StringIO()):
    import importlib
    lc=importlib.import_module("literal-counts")
costs=defaultdict(lambda:[0]*6)
distrib=[]
for name in sorted(lc.pair):
    if '-short-' in name: continue
    terms=[x.encode() for x in (lc.data/(name+'.rules')).read_text().splitlines()]
    docs=(lc.data/(name+'.docs')).read_text().splitlines()
    leads={w[0] for w in terms}
    m=max(map(len,terms))
    for text,prior in zip(docs,lc.trace[name,'find_all_into']):
        if int(prior['lanes'])==0: continue
        raw=text.encode()
        start=next(i for i,b in enumerate(raw) if b in leads) if len(leads)<=3 else next(i for i,b in enumerate(raw) if b>127)//64*64
        n=len(raw)-start
        if len(leads)>3 and (n>=4096 or (m<=n//12 and len(terms)>n//4)):continue
        stride=(n-m+1)//4
        width=n-3*stride
        steps=set()
        for word in terms:
            i=raw.find(word,start)
            while i!=-1:
                end=i+len(word)-start
                if end>width:
                    steps.add((end-width-1)%stride+width-stride+1)
                i=raw.find(word,i+1)
        steps=sorted(steps)
        distrib.append(len(steps))
        for cap in [8,16,32,48,64,96,128,144,160,192,224,256,341,512,768,1024]:
            if len(steps)>cap:
                done=steps[cap]
                serial=n-done+min(m-1,done)
                advances=4*done+serial
            else:
                serial=0
                advances=4*width
            if cap==8: assert advances==int(prior['byte_dfa'])
            row=costs[cap]
            for k,amount in enumerate([serial!=0,serial,advances, 0 if serial else 3*len(steps),min(len(steps),cap),len(steps)==cap]):row[k]+=amount
print('rows,max',len(distrib),max(distrib))
print('cap,stack64B,serialRows,serialSteps,steps,drainChecks,columnWrites,atLimit')
for cap,row in costs.items(): print(cap,cap*24,*row)
