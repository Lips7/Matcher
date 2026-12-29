"""Independent integer checks for a rotated flat Aho–Corasick transition table."""
from itertools import combinations, product
from collections import Counter
from functools import reduce
from operator import or_

U32 = (1 << 32) - 1
I32 = (1 << 31) - 1
stats = Counter()


def signed(x):
    return x if x <= I32 else x - (1 << 32)


def check_bounds(width, size, split, exhaustive=False):
    last = size - width
    root = size - split
    assert 0 < root <= last and size <= I32
    tests = [0, 1, I32, I32 + 1, U32, -root-1, -root, -root+1,
             split-width-1, split-width, split-width+1, last, last+1]
    if exhaustive:
        tests.extend(range(-size, size))
    for x in tests:
        raw = x & U32
        accessible = ((raw + root) & U32) <= last
        physical = root + signed(raw)
        assert accessible == (0 <= physical and physical + width <= size)
    stats['bounds_cases'] += len(tests)


def check(words):
    prefixes = {w[:i] for w in words for i in range(len(w) + 1)}
    prefixes = sorted(prefixes, key=lambda p: (len(p), p))
    letters = [b''] + [bytes([c]) for c in sorted(set(b''.join(words)))]
    width, count = len(letters), len(prefixes)
    size = count * width
    heads = []
    rows = {b'': 0}
    depth_limits = []
    lo, hi = width, size
    words_by_rank = sorted(enumerate(words), key=lambda iw: (-len(iw[1]), iw[0]))
    shortest = min(map(len, words))
    longest = max(map(len, words))
    for d in range(1, longest + 1):
        for p in (s for s in prefixes if len(s) == d):
            outputs = tuple(i for i,w in words_by_rank if p.endswith(w))
            if outputs:
                hi -= width
                heads.append(outputs)
                rows[p] = hi
            else:
                rows[p] = lo
                lo += width
        if shortest <= d < longest and (d - shortest) % 2 == 0:
            assert hi < size
            depth_limits.append((d, lo, (hi-size) & U32))
    assert lo == hi
    check_bounds(width, size, hi, exhaustive=True)
    encoded = lambda x: x if x < hi else (x - size) & U32
    root = size - hi
    transitions = [None] * size
    for p in prefixes:
        for c, letter in enumerate(letters):
            target = max((s for s in prefixes if (p + letter).endswith(s)), key=len) if c else b''
            transitions[rows[p] + c] = rows[target]
    rotated = list(map(encoded, transitions[hi:] + transitions[:hi]))
    for p in prefixes:
        state = encoded(rows[p])
        assert (signed(state) < 0) == (rows[p] >= hi)
        if signed(state) < 0:
            index = ((-state & U32) * (U32 // width)) >> 32
            assert heads[index] == tuple(i for i,w in words_by_rank if p.endswith(w))
            stats['accepting'] += 1
        for depth, first, limit in depth_limits:
            assert (first <= state < limit) == (len(p) > depth)
            stats['depth_tests'] += 1
        for c in range(width):
            at = root + signed(state) + c
            assert 0 <= at < size
            assert rotated[at] == encoded(transitions[rows[p] + c])
        stats['transitions'] += width
    stats['dictionaries'] += 1
    stats['states'] += count


small = [bytes(chars) for n in range(1,4) for chars in product(b'ab',repeat=n)]
for n in (1,2,3,4):
    for words in combinations(small,n):
        check(words)
for extra in [
    ('ab', 'zabxy', 'ab'), ('a', 'a', 'ba', 'baab', 'bb', 'c'),
    ('ab', 'aa', 'ab', 'ac', 'd', 'f', 'g', 'z', 'cde'),
    ('ß', 'あ', '🙂', '🙂xyz', '中', '字', '𐀀', 'a🙂', '\0!'),
    ('a', 'aaaaaa', 'aa', 'aab', 'aaa', 'aaaab', 'aba', 'x'),
]:
    check(tuple(w.encode() for w in extra))

for width in range(1,257):
    for capacity in (I32 // 4, I32):
        count = capacity // width
        size = count * width
        for matching in (1, count // 2, count - 1):
            check_bounds(width, size, size - width*matching)
            for k in (1, max(1,matching//2), matching):
                state = -k * width & U32
                assert ((-state & U32) * (U32 // width)) >> 32 == k-1
                stats['index_extremes'] += 1
for lanes in (4,6):
    for values in product((0, I32, I32+1, U32),repeat=lanes):
        assert (signed(reduce(or_,values)) < 0) == any(signed(x) < 0 for x in values)
        stats['reductions'] += 1
for key in sorted(stats):
    print(key, stats[key])
