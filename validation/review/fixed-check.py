"""Check complete runs of dictionary labels returned by grouped UTF-8 traversal."""
from itertools import product
from pathlib import Path
from statistics import median
def run_codes(s, codes):
    pos = 0
    run = []
    for c in s:
        pos += len(c.encode())
        if c in codes:
            run.append((pos, codes[c]))
        elif run:
            yield tuple(run)
            run.clear()
    if run:
        yield tuple(run)
def two_table(codes):
    t = bytearray(1<<14)
    for c,code in codes.items():
        a,b = c.encode()
        t[(a | (b<<8))&0x3fff] = code
    return t
def grouped2(s, t):
    bs = s.encode()
    run = []
    for i in range(0,len(bs)-1,2):
        a,b = bs[i:i+2]
        left = t[(a | b<<8)&0x3fff]
        right = t[(b | bs[i+2]<<8)&0x3fff] if i+2<len(bs) else 0
        assert not (left and right)
        if (not (left|right) or a<128) and run:
            yield tuple(run)
            run.clear()
        if left|right:
            run.append((i+2+bool(right), left|right))
    if run:
        yield tuple(run)
def grouped(s,codes,w):
    bs = s.encode()
    run,prior=[],0
    for i in range(0,len(bs)-w+1,w):
        block=bs[i:i+w]
        leads = [j for j,t in enumerate(block) if (t&0xe0 == 0xc0 if w==2 else t&0xf0==0xe0)]
        assert len(leads)<=1
        j=leads[0] if leads else 0
        code=codes.get(bs[i+j:i+j+w].decode()) if leads else 0
        if (not code or j!=prior) and run:
            yield tuple(run)
            run.clear()
        if code:
            run.append((i+j+w,code))
            prior=j
    if run:
        yield tuple(run)
def test():
    alphabet='aЖםë山タ♫🐮'
    c2={'Ж':1,'ם':2}
    c3={'山':1,'タ':2}
    table=two_table(c2)
    n=0
    for length in range(7):
        for a in product(alphabet,repeat=length):
            s=''.join(a)
            expect=tuple(run_codes(s,c2))
            assert tuple(grouped2(s,table))==expect,s
            assert tuple(grouped(s,c2,2))==expect,s
            assert tuple(grouped(s,c3,3))==tuple(run_codes(s,c3)),s
            n+=1
    print('checked symbolic UTF-8 strings',n)
def trie_size(words):
    a=sorted(w.encode() for w in words)
    return sum(len(x)-next((i for i,(u,v) in enumerate(zip(x,y)) if u!=v),min(len(x),len(y))) for x,y in zip(a,[b'']+a))
def real():
    print('dictionary\twidths\tlabels\twords\tminimal_any\tminimal_first\tany_edges_frac\tfirst_edges_frac\tlong_docs\tlong_hits\tmedian_first_end')
    base=Path('/workspace/scratch/continuum/main')
    roots=[base/'vocab/external',base/'unseen/data/external']
    paths=sorted([*Path('/workspace/Matcher/target/bench-data').glob('*.txt'),*(p for r in roots for p in r.glob('*-long-*.rules'))])
    for path in paths:
        w=set(path.read_text().splitlines())
        chars=sorted(set(''.join(w)))
        widths={len(c.encode()) for c in chars}
        pf={x for x in w if not any(x[:i] in w for i in range(1,len(x)))}
        anyw={x for x in pf if not any(x[i:j] in w for i in range(1,len(x)) for j in range(i+1,len(x)+1))}
        size=trie_size(w)
        if path.suffix=='.rules':
            docs=path.with_suffix('.docs').read_text().splitlines()
            if widths in ({2},{3}):
                width=next(iter(widths))
                codes={c:i+1 for i,c in enumerate(chars)}
                if width==2:
                    table=two_table(codes)
                for d in docs:
                    expect=tuple(run_codes(d,codes))
                    assert tuple(grouped(d,codes,width))==expect
                    if width==2:
                        assert tuple(grouped2(d,table))==expect
            starts={}
            for x in w: starts.setdefault(x[0],[]).append(x)
            first=[]
            for d in docs:
                end=min((i+len(x) for i,c in enumerate(d) for x in starts.get(c,()) if d.startswith(x,i)),default=None)
                if end is not None: first.append(len(d[:end].encode()))
        else: docs,first=[],[]
        print(path.stem,','.join(str(t) for t in sorted(widths)),len(chars),len(w),len(anyw),len(pf),round(trie_size(anyw)/size,3),round(trie_size(pf)/size,3),len(docs),len(first),median(first) if first else '-',sep='\t')
if __name__=='__main__':
    test()
    real()
