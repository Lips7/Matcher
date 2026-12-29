"""Offline candidate and boundary counts for the nine stable mixed inputs.

This model covers the three generated mixed-small/mixed panels only.
The 32-rule long and both shorter shapes can use Quads. The 256-rule
long fixture is an unmeasured gate control. No timing or compilation.
"""
import argparse
from collections import Counter, defaultdict
from pathlib import Path
import re

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--scratch', type=Path, default=Path('/workspace/scratch'))
parser.add_argument('--repo', type=Path, default=Path('/workspace/Matcher'))
args = parser.parse_args()
transform = args.repo / 'matcher_rs/process_map/NORMALIZE.txt'
norm = dict(line.split('\t', 1) for line in transform.read_text().splitlines())
translation = str.maketrans(norm)
assert all(norm.values())
sources = [('flow/data', 'de en es'), ('flow/confirm-log/work/data', 'fr it nl'),
           ('horizon/hold/data', 'pt ro sv')]
case_mask = bytes(x & 223 for x in range(256))


def spellings(rules):
    entries = defaultdict(set)
    for i, rule in enumerate(rules):
        assert ('&' in rule) == bool(i % 2)
        for term in re.split('[~&]', rule):
            word = term.replace(r'\b', '')
            assert word.isascii() and word.isalpha() and word.islower() and 4 <= len(word) <= 64
            entries[word].add((i % 2 == 0, word != term))
    return entries


def pairs(a, b, c, d):
    return tuple((x - 2*y) & 63 for x, y in (
        (a,b), (b,c), (c,a), (c,d), (d,b), (d,a),
        (b,a), (c,b), (a,c), (d,c), (b,d), (a,d)))


def slot(first):
    return (((int.from_bytes(first, 'little') | 0x20202020) * 0x9e3779b1) & 0xffffffff) >> 20


def buckets(keys):
    tables = [[0]*64 for _ in range(12)]
    load = [0]*8
    chains = defaultdict(list)
    for word in sorted(keys):
        head = word[:4].upper().encode()
        xs = pairs(*head)
        # Rust max_by_key chooses the last winner on ties.
        best = max((6*sum(bool(table[x] & (1 << i)) for table,x in zip(tables,xs))
                    - load[i], i) for i in range(8))[1]
        for table,x in zip(tables,xs):
            table[x] |= 1 << best
        load[best] += 1
        chains[slot(head)].append(word)
    assert max(map(len, chains.values())) <= 16
    return tables, chains


def band(width):
    return '4' if width == 4 else '5-8' if width <= 8 else '9+'


def verify(p, raw, word, counts):
    n = len(word)
    if p+n > len(raw):
        return False
    prefix = raw[p:p+n]
    key = word.encode()
    counts['verify'] += 1
    counts['verify'+band(n)] += 1
    for i, c in enumerate(key):
        counts['old_bytes'] += 1
        if i < 4:
            counts['old_head'] += 1
        if prefix[i] | 32 != c:
            return False
    return True


def tail(p, raw, word, counts):
    n = len(word)
    if n == 4 or p+n > len(raw):
        return
    prefix = raw[p:p+n]
    key = word.encode()
    if prefix[:4].lower() != key[:4]:
        return
    counts['suffix_tests'] += 1
    for a,b in zip(prefix[4:], key[4:]):
        counts['head_tail_bytes'] += 1
        if a | 32 != b:
            break
    if n > 8 and prefix[-4:].lower() == key[-4:]:
        counts['middle_tests'] += 1
        for a,b in zip(prefix[4:-4], key[4:-4]):
            counts['middle_bytes'] += 1
            if a | 32 != b:
                break


def probe(flat, tables, chains, counts):
    raw = flat.encode()
    clean = raw.translate(case_mask)
    counts['bytes'] += len(raw)
    work = 0
    hits = 0
    for p in range(len(raw)-3):
        a,b,c,d = clean[p:p+4]
        flags = tables[0][(a-2*b)&63]
        if not (flags & tables[1][(b-2*c)&63]):
            continue
        for table, x in zip(tables, pairs(a, b, c, d)):
            flags &= table[x]
            if not flags:
                break
        if not flags:
            continue
        if work > 6 + p//12:
            counts['fallback'] += 1
            return None
        work += 1
        counts['candidates'] += 1
        for word in chains.get(slot(raw[p:p+4]), ()):
            hits += verify(p, raw, word, counts)
            tail(p, raw, word, counts)
    return hits


def report(doc, flat, keys, counts, retire):
    # One owner per scope+guard for these count-one, one-alternative facts.
    # Positive and veto occurrences share the same condition.
    src = [i for i,c in enumerate(doc) for _ in norm.get(c,c)]
    hits = 0
    for word,sinks in keys.items():
        previous = -1
        done = False
        while (i := flat.find(word,previous+1)) >= 0:
            previous = i
            j = i+len(word)
            hits += 1
            counts['hits'] += 1
            counts['hits'+band(len(word))] += 1
            if done:
                counts['retired'] += 1
                continue
            accepted = True
            for raw,guarded in sinks:
                l,r = src[i],src[j-1]+1
                if raw and doc[l:r] != word:
                    accepted = False
                    continue
                if guarded:
                    text,left,right = (doc,l,r) if raw else (flat,i,j)
                    sides = (text[left-1] if left else ' ', text[right] if right < len(text) else ' ')
                    counts['guards'] += 1
                    counts['ascii_edges'] += all(ch.isascii() for ch in sides)
                    if any(ch == '_' or ch.isalnum() for ch in sides):
                        accepted = False
                        counts['guard_reject'] += 1
            done = retire and accepted
    return hits


def summarize(path, lang, shape, count):
    name = lang + '-' + shape + '-mixed'
    docs = (path / (name + '.docs')).read_text().splitlines()
    rules = (path / (name + '.rules')).read_text().splitlines()
    assert docs == (path / (name + '-small.docs')).read_text().splitlines()
    assert rules[:32] == (path / (name + '-small.rules')).read_text().splitlines()
    keys = spellings(rules[:count])
    assert len({w[0] for w in keys}) >= 4
    assert len(keys) > 64 or sum(map(len,keys)) <= 512
    tables, chains = buckets(keys)
    counts = Counter(docs=len(docs), words=len(keys))
    for w in keys:
        counts['words'+band(len(w))] += 1
        counts['old64'] += 24+len(w)
        counts['head64'] += 32+len(w)-4
        counts['book64'] += 24+max(0,len(w)-8)
        counts['old32'] += 12+len(w)
        counts['head32'] += 20+len(w)-4
        counts['book32'] += 24+max(0,len(w)-8)
    counts['book64'] += 16
    counts['book32'] += 8
    for doc in docs:
        flat = doc.translate(translation)
        long = len(doc.encode()) >= 4096
        assert long == (shape == 'long')
        assert (len(flat.encode()) >= 4096) == long
        if long and len(keys) > 128:
            counts['blocked'] += 1
            continue
        counts['borrowed'] += not any(ord(c)>127 and c in norm for c in doc)
        hits = probe(flat,tables,chains,counts)
        actual = report(doc,flat,keys,counts,long)
        if hits is not None and len(flat.encode()) >= 4:
            assert hits == actual
    return counts


columns = ('docs blocked borrowed bytes words words4 words5-8 words9+ candidates fallback '
           'verify verify4 verify5-8 verify9+ hits hits4 hits5-8 hits9+ retired guards ascii_edges '
           'guard_reject old_bytes old_head head_tail_bytes suffix_tests middle_tests middle_bytes '
           'old64 head64 book64 old32 head32 book32').split()
print('shape', 'rules', 'source', *columns, sep='\t')
for size in [32, 256]:
    for shape in ('long','medium','short'):
        total = Counter()
        for folder, languages in sources:
            for lang in languages.split():
                counts = summarize(args.scratch/folder/'external', lang, shape, size)
                print(shape, size, lang, *(counts[x] for x in columns), sep='\t', flush=True)
                total += counts
        print(shape, size, 'all', *(total[x] for x in columns), sep='\t', flush=True)
