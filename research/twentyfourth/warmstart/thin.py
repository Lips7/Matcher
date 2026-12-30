"""Alternative overlap adjustments using 2 or 4 bytes and reduced arithmetic."""
from compare import *
def experiments(keys,docs):
    m=max(map(len,keys));full=m-1
    if not 8<=m<=255:return {}
    masses={2:Counter(),4:depths(keys,14,1)}
    for k in keys:
        for i in range(len(k)-1):
            p=k[i:i+2]
            masses[2][p]=max(masses[2][p],i+1)
    c=defaultdict(Counter)
    for doc in docs:
        data=doc.translate(plan.fold).encode()
        n=len(data)
        if (n>=384 or (n>=128 and m<=n//12)) and m<=64:L=6
        elif n>=64 and m<=n//4:L=4
        else:continue
        old,w=layout(n,L,full)
        r=c[L]
        r.update(docs=1,old=w*L)
        for size in [2,4]:
            q=(n+2-size)//L;table=masses[size]
            depths_i=[table[slot(data[i*q-1:i*q+size-1],14 if size==4 else 0)] for i in range(1,L)]
            exact=max((x+i-1)//i for i,x in enumerate(depths_i,1))
            grouped=max((x+(1<<((i).bit_length()-1))-1)>>((i).bit_length()-1) for i,x in enumerate(depths_i,1))
            ungrouped=max(depths_i)
            cheap=0
            for i,x in enumerate(depths_i,1):
                cheap|=min(full,size-2+L*((x+i-1)//i))
            for label,stride in [('exact',q-exact),('group',q-grouped),('max',q-ungrouped),('member',old if any(depths_i) else q),('or',(n-cheap)//L)]:
                r[str(size)+label]+=max(0,stride-old)*L*(L-1)
    return c

def main():
    totals=defaultdict(Counter)
    for fam,name,width,keys,docs in corpus():
        tag='case' if fam=='case' else fam if fam in ('books','vocab') else 'other'
        size='all' if tag!='case' else name.split('-')[-1]
        data=experiments(keys,docs)
        for L,c in sorted(data.items()):
            for k in [size] if size=='all' else [size,'all']:
                totals[tag,k,width,L].update(c)
    fields=[str(size)+mode for size in [2,4] for mode in ['exact','group','or','max','member']]
    print('tag size width lanes enabled old',*fields)
    for row,c in sorted(totals.items()):
        print(*row,c['docs'],c['old'],*(f"{c[k]/c['old']:.2%}" for k in fields))
if __name__=='__main__':main()
