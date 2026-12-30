"""Replay NON_ASCII_FOLD prefix admission (mapping/prefix.rs), no matching worker execution."""
import csv,sys,hashlib
from pathlib import Path
here=Path(__file__).resolve().parent
scratch=Path(sys.argv[1]) if len(sys.argv)>1 else Path('/workspace/scratch')
source=scratch/'ongoing/main/solid16/matcher_rs'
docs=scratch/'rethink/mine/compounds/external'
norm={k for k,v in (r.split('\t') for r in (source/'process_map/NORMALIZE.txt').read_text().splitlines()) if not v.isascii()}
table=bytearray(256)
for ch in norm:
    b=ch.encode()
    assert len(b)>=2
    table[b[0]] |= 1<<((b[1]&63)>>3)
gen=list((scratch/'validated-solid16-target/release/build/matcher_rs').glob('*/out/transform_prefix.bin'))
if gen:assert len(gen)==1 and gen[0].read_bytes()[15*256:16*256]==table
print('NON_ASCII_FOLD prefix sha256',hashlib.sha256(table).hexdigest())
def profile(doc,N):
    b=doc.encode()
    assert not (set(doc)&norm)
    pos=hits=0
    while pos+N<len(b):
        pending=sum(bool(table[b[i]] & 1<<((b[i+1]&63)>>3)) for i in range(pos,pos+N))
        if pending>N//8:break
        hits+=pending
        pos+=N
    while pos<len(b) and b[pos]&192==128:pos+=1
    return [len(b), pos, hits, len(b[pos:].decode()), int(pos==0)]
print('lang band block n bytes prechecked_bytes exact_checks_in_vector scalar_suffix_scalars first_block_dense')
for lang in ['ar','he','hi']:
    for band in ['long','medium']:
        rows=(docs/f'{lang}-{band}-head128.docs').read_text().splitlines()
        assert all(len(d.encode())>=128 for d in rows)
        for N in [64,32,16]:
            totals=map(sum,zip(*(profile(d,N) for d in rows)))
            print(lang,band,N,len(rows),*totals)
