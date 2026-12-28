from pathlib import Path
exec((Path(__file__).parent/'masks.py').read_text().split('print(\'case')[0])
for tri in (0,1):
    ss=[('key%08x'%(i*0x9e3779b9%2**32)).encode() for i in range(32)] + (['界'.encode()] if tri else [])
    for n,m in [(16,1),(32,1),(64,13),(16,-3)]:
        def hs(x):
            a,b,c,d=x if len(x)==4 else x+b'\0'
            return tuple((x+m*y)&(n-1) for x,y in [(a,b),(b,c),(c,a),(c,d),(d,b)])
        M=[[0]*n for _ in range(3)]+[[1]*n for _ in range(2)]
        for x,w,o in words(ss):
            b=0 if len(w)==3 else 1+ss.index(w)%7
            for t,i in zip(M,hs(x)):t[i]|=1<<b
        cost=sum(prod(sum(bool(t&(1<<k)) for t in row) for row in M) for k in range(8))/n**5*48
        def accepts(x):
            r=255
            for t,i in zip(M,hs(x)):r &= t[i]
            return r
        fails=[]
        for w in ss:
            t=b'_'*64+w+b'_'*64
            until=0
            for i in range(len(t)-3):
                if accepts(t[i:i+4]):
                    until=max(until,i)+12
                    if until>i+24:fails.append((i,w));break
                    if i>=64 and (t[i:i+4],w,i-64) in list(words(ss)):break
        print(tri,n,m, round(cost,3), accepts(b'____'), fails[:4])
