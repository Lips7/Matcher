"""Static row-layout checks. No Rust or worker execution."""
from csv import DictReader
from pathlib import Path
from random import Random

rng=Random(0xDAC0)
cap=2<<20
def check(n, accepting, w, budget):
    first=(n-accepting)*w
    old=n*w
    cut=1<<(first-w).bit_length()
    delta=max(0,cut-first)
    relocated=4*(old+delta)<=min(budget,cap)
    if delta and not relocated:
        cut=first
        delta=0
    new=old+delta
    def shift(x):
        return x+delta if x>=first else x
    def head(size,x):
        return ((size-x)*((2**32-1)//w))>>32
    assert 0<=delta<first and new<=2**32-1
    if delta:
        assert 4*new<=min(budget,cap)
    low=n-accepting
    top=shift(old-w)
    for i in {0,low-1,low,n-1,rng.randrange(n)}:
        x=i*w
        y=shift(x)
        assert 0<=y<=top and y+w<=new
        assert (x>=first)==(y>=cut)
        if x>=first:
            assert head(old,x)==head(new,y)==n-1-i
        lo=rng.randint(1,low)*w
        hi=rng.randint(low,n)*w
        assert (lo<=x<hi)==(lo<=y<hi+delta)
    if cut.bit_count()==1:
        assert first-w<cut<=first+delta
        for count in [4,6]:
            merged=0
            any_hit=False
            for _ in range(count):
                state=shift(rng.randrange(n)*w)
                merged|=state
                any_hit|=state>=cut
            assert (merged>=cut)==any_hit
    return delta

cases=0
for w in range(2,257):
    for low in [1,2,3,4,5,6,7,8,11,12,17,31,33,62,144,497,1025,16501,65537]:
        accept=rng.randint(1,75)
        n=low+accept
        for budget in [n*w*4,cap]:
            check(n,accept,w,budget)
            cases+=1
print('synthetic layouts',cases)
with (Path(__file__).resolve().parent/'layouts.tsv').open() as f:
    panel=list(DictReader(f,delimiter='\t'))
for row in panel:
    gap=check(*(int(row[key]) for key in ['n','heads','width']),10<<20)
    assert gap*4==int(row['gapBytes'])
print('archived layouts',len(panel))
print('compact fallback false positive',4|16, 'at cutoff',20)
assert (4|16)>=20 and max(4,16)<20
