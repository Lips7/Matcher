"""Finite static checks for source witnesses and the adaptive state-log layout.
This script exercises mathematical models, not the Rust workers."""
from collections import Counter
from hashlib import sha256
from itertools import product
from pathlib import Path

root = Path(__file__).resolve().parent
table = (root / '../eleventh/folded/matcher_rs/process_map/NORMALIZE.txt').read_bytes()
assert sha256(table).hexdigest() == '213d1eb579b7b88cdd1ddf6eb20234c66d3a958b58e8c07bfc799ab85dae3ca3'
norm = dict(row.split('\t') for row in table.decode().splitlines())
fold = str.maketrans(norm)
ascii_only = str.maketrans({chr(i): chr(i).lower() for i in range(128)})
assert all(norm.values())
assert all(chr(i).translate(fold) == chr(i).lower() for i in range(128))
assert all(v.translate(fold) == v for v in norm.values())
assert all(v.translate(ascii_only) == v for v in norm.values())

# Scalar indices suffice for counting. The generated guard classes are
# sampled on simple neighbors. The proof in independent.md uses the actual
# build-time Rust edge table, without assuming a Unicode database version.
def edges(before, after):
    def word(c):
        return c == '_' or c.isalnum()
    return 1 << ((not word(before)) + (2 * (not word(after))))


def occurrences(text, word):
    j = text.find(word)
    while j != -1:
        yield j, j + len(word)
        j = text.find(word, j + 1)


def observed(text, key):
    return {(a,b,edges(text[a-1:a] if a else '', text[b:b+1]))
            for a,b in occurrences(text, key)}


def source_check(text, counts):
    clean = not any(c in norm and not c.isascii() for c in text)
    flat, src = text.translate(fold), text.translate(ascii_only)
    p = [0]
    for char in text:
        p.append(p[-1] + len(norm.get(char, char)))
    counts.update(docs=1, clean=clean)
    for raw in ('s','S','ss','SS','ß','Ｓ','sS','sß','Ａ','a','A','as','aS','aa',
                'f','ﬃ','ffi','i','if','tm','ssx','aé','aÉ','k','K','dog','cat','Ｃat'):
        key = raw.translate(fold)
        assert key.translate(fold) == key
        raw_found, norm_found = set(), set()
        for a, b in occurrences(src, key):
            # Normalization classes of the two adjacent source scalars.
            before = norm.get(text[a-1],text[a-1])[-1] if a else ''
            after = norm.get(text[b],text[b])[0] if b < len(text) else ''
            norm_found.add((p[a],p[b],edges(before,after)))
            if (text[a:b] == raw if key != raw else not any('A'<=c<='Z' for c in text[a:b])):
                raw_found.add((a,b,edges(text[a-1:a] if a else '',text[b:b+1])))
        orig = observed(text, raw)
        mapped = observed(flat, key)
        assert raw_found <= orig and norm_found <= mapped, (text, raw)
        if clean:
            assert raw_found == orig and norm_found == mapped, (text, raw)
        counts.update(keys=1, raw_lost=len(orig-raw_found), extra=len(mapped-norm_found),
                      source_hits=len(raw_found)+len(norm_found))

counts = Counter()
for n in range(1,4):
    for cs in product('sSaAßＳﬃi™⑴.ÉéK_', repeat=n):
        source_check(''.join(cs),counts)
for text in ['ssß', '™dog™', '⑴dog⑴', 'catＣatＣat', 'ﬃffix', 'KéAÉß', 'aaＳa', 'Ｃat Cat cat']:
    source_check(text, counts)
print('source', dict(counts))

# Every write is in bounds. Earliest covering lane writes last. A nonempty
# part owned by a later lane has enough input history before its first byte.
windows = 0
for n in range(4097):
    for overlap in range(64):
        stride = max(0,n-overlap)//6
        width = n-5*stride
        assert width >= stride and 5*stride+width == n
        previous_end = 0
        for i in range(6):
            start, end = i*stride, i*stride+width
            assert 0 <= start <= previous_end <= end <= n
            if i and previous_end < end:
                assert previous_end - start >= overlap
            previous_end = end
        assert previous_end == n
        windows += 1
print('all length and overlap layouts', windows)

# Check progress and storage at first/next/overflow cuts including large
# conceptual inputs. Exercise every supported overlap count.
cuts = 0
for overlap in range(64):
    for begin in (0,384,384+8192,384+2*8192):
        for remaining in (1,15,16,63,64,383,384,767,768,4095,4096,4097,8191,8192,8193,16384,
                          4096-overlap,4097-overlap,8192-overlap,
                          (1<<31)-1-begin,(1<<63)-1-begin):
            start = max(0,begin-overlap)
            limit = 4096-(begin-start)
            take = min(limit,(remaining+overlap)//2) if remaining>limit else remaining
            end = begin+take
            assert 0 < take <= remaining and end-start <= 4096
            assert end-start - (begin-start) == take
            cuts += 1
print('chunk progress and bound samples', cuts)
