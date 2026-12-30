"""Lane steps, proof sensitivity and argument checks. No native scanner or timings."""
from screen import Counter,defaultdict,slot,depths,corpus,plan,selected,here

def layout(n,lanes,overlap):
    stride=max(0,n-overlap)//lanes
    return stride,n-(lanes-1)*stride

def evolve(e,f,u,b):
    while u and b not in e[u]:
        u=f[u]
    return e[u].get(b,0)

def evaluate(keys,docs):
    m=max(map(len,keys));full=m-1
    table=depths(keys,14,1)
    machine=plan.Machine(keys)
    e=machine.edges;f=machine.fail;out=machine.ends
    c=defaultdict(Counter)
    for doc in docs:
        data=doc.translate(plan.fold).encode()
        n=len(data)
        if (n>=384 or (n>=128 and m<=n//12)) and m<=64:L=6
        elif n>=64 and m<=n//4:L=4
        else:L=1
        r=c[L];r['docs']+=1
        if L==1:continue
        old,w=layout(n,L,full);q=(n-2)//L
        enabled=8<=m<=255
        probes=[slot(data[i*q-1:i*q+3],14) for i in range(1,L)] if enabled else []
        shift=max(((table[j]+i-1)//i for i,j in enumerate(probes,1)),default=0)
        overlap=min(full,2+L*shift) if enabled else full
        new,v=layout(n,L,overlap)
        assert old<=new and v<=w
        assert new==old or new==q-shift
        r.update(enabled=int(enabled),saved=int(v<w),steps=w,old=L*w,new=L*v,extra=L*w-n,probes=len(probes),
                 lines=len({p//64 for p in probes}),bytes=n,nonzero=int(shift>0),all5=int(shift==0 and enabled))
        serial=[];state=0;first=None
        for b in data:
            state=evolve(e,f,state,b)
            serial.append(state)
            if first is None and out[state]:first=len(serial)
        for stride,width,mode in [(old,w,'old'),(new,v,'new')]:
            pending=set();positive=set();owners=0
            for lane in range(L):
                u=0
                for step in range(width):
                    j=lane*stride+step
                    u=evolve(e,f,u,data[j])
                    own=not lane or step>=width-stride
                    if out[u]:
                        positive.add(step)
                        if own and lane:pending.add(step)
                    if own:
                        assert j==owners and u==serial[j]
                        owners+=1
            assert owners==n
            r[mode+'positive']+=len(positive);r[mode+'later']+=len(pending)
            r[mode+'early']+=L*min(width,first or width)
            r[mode+'ownerEqual']+=owners
        if enabled and first and first<=v:r['early_no_gain']+=1
    return c

def main():
    totals=defaultdict(Counter);detail=[]
    for fam,name,width,keys,docs in corpus():
        tag='case' if fam=='case' else fam if fam in ('books','vocab') else 'other'
        size='all' if tag!='case' else name.split('-')[-1]
        data=evaluate(keys,docs)
        if name in selected:assert round(data[4]['docs']/len(docs),4)==selected[name]
        for L,c in sorted(data.items()):
            if L==1 or not c['docs']:continue
            c['sets']=1
            detail.append((name,width,L,c))
            for k in [size] if size=='all' else [size,'all']:
                totals[tag,k,width,L].update(c)
    fields='sets docs bytes enabled saved nonzero probes lines old new extra oldpositive newpositive oldlater newlater oldearly newearly early_no_gain newownerEqual'.split()
    import sys
    from pathlib import Path
    output=here/'compare.tsv' if len(sys.argv)==1 else Path(sys.argv[1])
    with output.open('w') as fp:
        print('name','width','lanes',*fields,sep='\t',file=fp)
        for name,width,L,c in detail:
            print(name,width,L,*(c[k] for k in fields),sep='\t',file=fp)
    print('tag size width L',*fields,'save% firstPositive% moves/probe')
    for row,c in sorted(totals.items()):
        print(*row,*(c[k] for k in fields),f"{1-c['new']/c['old']:.2%}",f"{1-c['newearly']/c['oldearly']:.2%}",f"{(c['old']-c['new'])/max(c['probes'],1):.2f}")
if __name__=='__main__':main()
