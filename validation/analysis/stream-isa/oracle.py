"""Exhaustive model of the two 16-lane mask reductions. No machine-code execution."""
from random import Random
MASK=(1<<32)-1

def neon(v):
    # Split each four-word vector into eight halfwords. UZP1 collects evens.
    def half(start):
        wide=[h for w in v[start:start+8] for h in (w&65535,w>>16)]
        return [w&(1<<i) for i,w in enumerate(wide[::2])]
    return sum(a|(b<<8) for a,b in zip(half(0),half(8),strict=True))&65535

def wasm(v):
    # Signed narrowing 32->16->8 maps all-bits-set to -1 at both steps.
    def narrow(x,bits):
        signed=x-(1<<(bits*2)) if x>>(bits*2-1) else x
        return max(-(1<<(bits-1)),min(signed,(1<<(bits-1))-1)) & ((1<<bits)-1)
    return sum((narrow(narrow(x,16),8)>>7)<<i for i,x in enumerate(v))

def check(states,first):
    flags=[MASK if x>=first else 0 for x in states]
    expected=sum((x>=first)<<i for i,x in enumerate(states))
    assert expected==neon(flags)==wasm(flags)
    return expected

for bits in range(65536):
    row=[0x80000000 if bits&(1<<i) else 0x7fffffff for i in range(16)]
    full=check(row,0x80000000)
    assert full==bits
    scalar=0
    for n in range(17):
        assert scalar==full&((1<<n)-1)
        if n<16:scalar|=(row[n]>=0x80000000)<<n
rng=Random(0x32351e04)
for first in [0,1,3,0x7fffffff,0x80000000,0x80000001,MASK-1,MASK]:
    for _ in range(256):
        check([rng.choice([0,MASK,(first-1)&MASK,first,(first+1)&MASK,rng.getrandbits(32)]) for i in range(16)],first)
print('PASS 65536 full masks, 1114112 scalar prefixes, 2048 mixed unsigned vectors')
