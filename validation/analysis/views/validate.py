"""Scalar-oracle check for the proposed sparse normalization cursor and source map.
The Rust changed_suffix primitive is modeled by a linear key lookup.
No Rust worker or compiler required.
"""
from bisect import bisect_left,bisect_right
from collections import Counter
import hashlib
from pathlib import Path
import random
import sys

repo=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).resolve().parent/'trial'
path=repo/'matcher_rs/process_map/NORMALIZE.txt'
print('NORMALIZE.txt', hashlib.sha256(path.read_bytes()).hexdigest())
norm=dict(line.split('\t',1) for line in path.read_text().splitlines())
assert all(norm.values())
assert all(norm.get(chr(i),chr(i))==chr(i).lower() for i in range(128))
assert all(v.encode()==v.encode().lower() for v in norm.values())
keys={k for k in norm if not k.isascii()}
print(len(norm),'keys,',len(keys),'non-ASCII')
counts=Counter()


def check(s):
    # The reference assigns every normalized scalar its original source bytes.
    starts=[0]
    expected=[]
    source=[]
    for c in s:
        starts.append(starts[-1]+len(c.encode()))
        replacement=norm.get(c,c)
        expected.append(replacement)
        source.extend([(starts[-2],starts[-1])]*len(replacement))
    expected=''.join(expected)
    counts['rows']+=1
    counts['input_scalars']+=len(s)
    counts['output_scalars']+=len(source)
    data=s.encode()
    i=next((j for j,c in enumerate(s) if c in keys),len(s))
    if i==len(s):
        counts['borrowed']+=1
        assert expected.encode()==data.lower()
        return

    # Model the iterator in views11.patch, including the probe spacing.
    begin=starts[i]
    probe=begin+1
    probes=0
    output=bytearray()
    cursor=0
    spans=[]
    def copy(end):
        if end==cursor:return
        output.extend(data[cursor:end])
        if spans: spans.append((len(output),cursor,end,True))

    while True:
        offset=starts[i]
        if offset>=probe:
            probes+=1
            while i<len(s) and s[i] not in keys:i+=1
            probe=offset+64
        if i==len(s):break
        c=s[i]
        i+=1
        if c.isascii() or c not in norm:continue
        value=norm[c]
        start,end=starts[i-1:i+1]
        copy(start)
        if not spans and (len(value)>1 or len(value.encode())!=end-start) and output:
            spans.append((len(output),0,start,True))
        output.extend(value.encode())
        if spans or len(value)>1 or len(value.encode())!=end-start:
            spans.append((len(output),start,end,False))
        cursor=end
    copy(len(data))
    assert probes<=1+(len(data)-begin)//64
    assert output.lower()==expected.encode()
    counts['projected']+=1
    counts['spans']+=len(spans)
    counts['probes']+=probes
    ends=[span[0] for span in spans]

    # Every valid range is determined by an independent start and end.
    at=0
    for c,src in zip(expected,source,strict=True):
        end=at+len(c.encode())
        if spans:
            hi,lo,finish,copied=spans[bisect_right(ends,at)]
            left=finish-(hi-at) if copied else lo
            hi,lo,finish,copied=spans[bisect_left(ends,end)]
            right=finish-(hi-end) if copied else finish
            assert src==(left,right)
        else:
            assert src==(at,end)
        at=end


rng=random.Random(0x32351e04)
for n in (0,1,7,8,14,15,16,29,31,32,59,60,61,62,63,64,65,66,125,126,127,128,129,255,4095,8192):
    gap='X'*n
    for text in (gap+'🙂', 'Aß'+gap+'Ａ'+gap+'𝕒', 'QÉ'+gap+'🙂'+gap+'ÐCAT', 'ßKＡＺ'*n+'ABC'):
        check(text)
for c in sorted(keys):
    check('Q'+c+'Y'+'Aa! '*19+'🙂ßX')
check('Q'.join(sorted(norm)))
sample=sorted(keys)
for _ in range(1200):
    chunks=[]
    for _ in range(rng.randrange(1,30)):
        if rng.randrange(2):chunks.append(rng.choice(sample))
        chunks.append(rng.choice(('Q','ab C','字','🙂','À','ß','Σ','AßX','\u0301'))*rng.randrange(0,35))
    check(''.join(chunks))
print('PASS', *[f'{k}={v}' for k,v in sorted(counts.items())])
