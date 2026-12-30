"""Check the one-posting proof independently from the mixed-index prototype."""
from collections import Counter, defaultdict
import csv
from itertools import product
from pathlib import Path
import re
import sys

repo, panel = map(Path, sys.argv[1:])
data = panel / 'data/external'
mapping = dict(line.split('\t', 1) for line in
               (repo / 'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if line)
assert len(mapping) == 6432 and all(len(c) == 1 and out for c, out in mapping.items())
translation = str.maketrans(mapping)

def words_and_docs(name):
    def read(suffix):
        return (data / (name+'-normalize.'+suffix)).read_text().splitlines()
    return read('rules'), read('docs')

def old_stream(keys):
    # All ASCII examples in this cross fit the small or folded dense planner.
    if not all(k.isascii() for k in keys):
        return False
    assert len(keys) >= 4 and sum(map(len, keys)) > 63  # no Shift
    assert all(re.search('[a-z]', k) for k in keys)
    assert len({k[0] for k in keys}) >= 4
    assert len(keys) > 64 or sum(map(len, keys)) <= 512
    assert (sum(map(len, keys))+1) * 4 * 256 <= 10 * 1024**2
    return True

def count():
    kinds = Counter()
    aggregates = defaultdict(Counter)
    cols = ['docs', 'active', 'active_positive', 'norm_out', 'avoided', 'alias_out',
            'mixed_identity', 'mixed_avoided']
    with open('ready.tsv', 'w') as f:
        write = csv.writer(f, delimiter='\t', lineterminator='\n').writerow
        write(['name', 'form'] + cols)
        for family, name, lang, band, scale, ndoc, nw, _ in csv.reader(
                (panel / 'cross.tsv').open(), delimiter='\t'):
            terms, docs = words_and_docs(name)
            assert len(terms) == int(nw) and len(docs) == int(ndoc)
            keys = Counter(t.translate(translation) for t in terms)
            assert len(keys) > 1
            stream = old_stream(keys)
            kind = 'stream' if stream else 'project'
            if band == 'short':
                kinds[kind] += 1
            stats = Counter()
            for text in docs:
                flat = text.translate(translation)
                outputs = aliases = 0
                for key, repeat in keys.items():
                    if key in flat:
                        outputs += repeat
                        aliases += repeat - 1
                stats['docs'] += 1
                stats['norm_out'] += outputs
                if not stream:
                    stats['active'] += 1
                    stats['active_positive'] += outputs > 0
                    stats['avoided'] += outputs
                    stats['alias_out'] += aliases
                # With the mixed plan, both scope postings share the original view.
                if len(text.encode()) <= 64 and not any(c in mapping for c in text):
                    stats['mixed_identity'] += 1
                    stats['mixed_avoided'] += sum(
                        (t if i % 2 == 0 else t.translate(translation)) in text
                        for i,t in enumerate(terms))
                elif text.isascii():
                    # Empty ASCII groups could also enable one-view delivery.
                    # None in this panel.
                    assert any(t.isascii() for t in terms[::2])
                    assert any(t.translate(translation).isascii() for t in terms[1::2])
            write([name,kind]+[stats[k] for k in cols])
            for group in ['all', family, kind, band]:
                aggregates[group].update(stats)
    print('dictionaries', dict(kinds))
    print('group', *cols)
    for group, stats in sorted(aggregates.items()):
        print(group, *(stats[k] for k in cols))

def adversary():
    # Independent scalar interval oracle. A spelling can start or finish
    # inside an expansion. Direct output and the per-ID minimum must agree.
    tests = [
        (['ß','SS','s','SSS','sS','sffi','ﬁ','fi','sffiα','Α','α'], 'ßsẞﬃfiＡΑα!'),
        (['aa','a','aA','A','aK','ａ','k','K','Α','Αk','κ'], 'KkＫaAＡΑκ'),
    ]
    tally = Counter()
    for words, alphabet in tests:
        keys = [s.translate(translation) for s in words]
        postings = defaultdict(list)
        for i,k in enumerate(keys):
            postings[k].append(i)
        for n in range(5):
            for chars in product(alphabet,repeat=n):
                text = ''.join(chars)
                expanded = text.translate(translation)
                a = b = 0
                owners = []
                for c in text:
                    b += len(c.encode())
                    owners += [(a,b)]*len(mapping.get(c,c))
                    a = b
                emitted = []
                for k, ids in postings.items():
                    lo = expanded.find(k)
                    if lo >= 0:
                        emitted.extend((i,owners[lo][0],owners[lo+len(k)-1][1]) for i in ids)
                exact = []
                for i,k in enumerate(keys):
                    candidates = [(owners[lo][0],owners[lo+len(k)-1][1])
                                  for lo in range(len(expanded)) if expanded.startswith(k,lo)]
                    if candidates:
                        exact.append((i,*min(candidates)))
                        tally['repeats'] += len(candidates)-1
                        tally['source_ties'] += len(candidates)-len(set(candidates))
                assert sorted(emitted) == exact,(words,text,exact,emitted)
                tally.update(rows=1,uses=len(words),outputs=len(exact))
    print('counterexample search',dict(tally))

count()
adversary()
