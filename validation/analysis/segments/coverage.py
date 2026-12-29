"""Static work for complete folded scans. Reads text, never executes a worker."""
from collections import Counter, defaultdict
from pathlib import Path
import csv
import statistics
import re

base = Path(__file__).resolve().parent
scratch = base.parents[2]
norm = dict(l.split('\t', 1) for l in (base / 'source/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
fold = str.maketrans(norm)
assert norm.get(' ', ' ') == ' '
panels = {
    'case': 'continuum/unstable/novel', 'rules': 'horizon/scope-log/ordinary',
    'west': 'flow/data', 'confirm': 'flow/confirm-log/work/data', 'hold': 'horizon/hold/data',
    'language': 'continuum/unstable/language', 'natural': 'rethink/mine/compounds',
    'held': 'ongoing/tenth/held/data', 'books': 'ongoing/eleventh/books/fixed/data',
}
dense = dict(l.split('\t') for l in (base.parents[1] / 'eleventh/evidence/active.tsv').read_text().splitlines())


def terms(rules):
    words = set()
    for i, rule in enumerate(rules):
        for key in re.split('[~&|]', rule):
            key = key.replace(r'\b', '').removesuffix('{2,}')
            assert key and not any(c in key for c in '{}\\'), key
            words.add(key if i % 2 == 0 else key.translate(fold))
    keys = [w.translate(fold).encode() for w in words]
    if (len(keys) >= 4 and all(re.search(b'[a-z]', k) and not re.search(b'[A-Z]', k) for k in keys)
            and (len(keys) > 64 or sum(map(len, keys)) <= 512)
            and len({k[0] for k in keys if k[:1].isascii()}) >= 4):
        return keys
    return []


def lanes(n, width):
    # Byte transition counts for the unfiltered six-lane schedule, before any replay.
    if n < 384 and (n < 128 or width > n // 12):
        return n, n
    assert 0 < width <= 64 and n <= 8192
    return 6 * (n - 5 * ((n - width + 1) // 6)), 0


def inspect(doc, width, limit):
    raw = doc.encode()
    c = Counter(docs=1, bytes=len(raw))
    mapped = [i for i, ch in enumerate(doc) if not ch.isascii() and ch in norm]
    if not mapped:
        return c
    c.update(active=1, materialized=len(raw))
    if len(raw) < limit:
        return c
    # raw space is one byte. Convert scalar indices to byte offsets.
    a = len(doc[:mapped[0]].encode())
    b = len(doc[:mapped[-1]+1].encode())
    left = raw.rfind(b' ', max(0, a-64), a) + 1
    right = raw.find(b' ', b, b+64)
    end = len(raw)
    if left < limit:
        left = 0
    if right == -1 or end-right < limit:
        right = end
    if not left and right == end:
        return c
    middle = raw[left:right].decode().translate(fold).encode()
    flat = doc.translate(fold).encode()
    assert raw[:left].lower() + middle + raw[right:].lower() == flat
    pieces = [x for x in (left, len(middle), end-right) if x]
    c.update(split=1, both=len(pieces)==3, starts=len(pieces)-1, prefix=left,
             suffix=end-right, saved=left+end-right, flat=len(flat))
    if len(flat) <= 8192 and width <= 64:
        prior, serial = lanes(len(flat), width)
        current = list(map(lambda n: lanes(n, width), pieces))
        c.update(prior=prior, extra=sum(x[0] for x in current)-prior,
                 serial=sum(x[1] for x in current)-serial)
    return c


def main(limit):
    counts = defaultdict(Counter)
    fixtures = {}
    for panel, root in panels.items():
        d = scratch / root / 'external'
        for line in (d / 'index.tsv').read_text().splitlines():
            name, kind, nd, nr = line.split('\t')
            if kind != 'mixed' or (panel == 'books' and '-long-' not in name):
                continue
            keys = terms((d / (name + '.rules')).read_text().splitlines())
            if not keys:
                continue
            assert all(b' ' not in k for k in keys)
            width = max(map(len, keys))
            docs = (d / (name + '.docs')).read_text().splitlines()
            assert int(nd) == len(docs)
            total = Counter(sets=1)
            for doc in docs:
                total.update(inspect(doc, width, limit))
            if panel in ('held', 'books'):
                counts['-'.join(name.split('-')[:2])].update(total)
            else:
                fixtures[name] = total
                lang, size, kind = name.split('-', 2)
                counts[size].update(total)
                if size == 'long':
                    counts['long-'+('de' if lang == 'de' else 'other')].update(total)
                    counts['long-'+('case' if panel == 'case' else 'rules' if panel == 'rules' else 'west')].update(total)
                    if name in dense:
                        counts['dense-'+dense[name]].update(total)
    fields = 'sets docs bytes active materialized split both starts prefix suffix saved flat prior extra serial'.split()
    print('limit', limit, 'raw bytes before projection. flat and transition totals only cover split docs.')
    print('panel', *fields)
    for group, c in sorted(counts.items()):
        print(group, *(c[k] for k in fields))


    by_cell = defaultdict(list)
    for source, panels_ in [('probe', 'novel-s novel-hold-s language-s natural-cjk natural-other rules-eval'),
                            ('exposure', 'confirm-eval hold-eval fresh-eval')]:
        root = base.parents[1] / 'eleventh' / source / 'runs'
        for panel in panels_.split():
            with (root / (panel + '-views11.tsv')).open() as src:
                for r in csv.DictReader(src, delimiter='\t'):
                    _, name, api = r['cell'].split('/')
                    if r['side'] == '1' and api in ('match_ids_into', 'find_all_into'):
                        by_cell[name, api].append(int(r['cpu_ns']) / (int(r['passes']) * int(r['units_per_pass'])))
    assert len(by_cell) == 774
    weights = defaultdict(Counter)
    for (name, api), samples in by_cell.items():
        ms = statistics.median(samples)
        rr = fixtures.get(name)
        q = Counter(cells=1, ns=ms)
        if rr:
            q.update(any_ns=ms*bool(rr['split']), row_proxy=ms*rr['split']/rr['docs'],
                     saved_bytes_proxy=ms*rr['saved']/rr['bytes'])
        weights['all'].update(q)
        if '-case' in name:
            weights['case'].update(q)
        if '-long-' in name:
            weights['long'].update(q)
            if '-case' in name:
                weights['long-case'].update(q)
            if not name.startswith('de-'):
                weights['non-de-long'].update(q)
    fields = 'cells ns any_ns row_proxy saved_bytes_proxy'.split()
    print('views11 side 1 median per unit. Sum across complete single ID and position cells')
    print('panel', *fields)
    for group, q in sorted(weights.items()):
        print(group, *(round(q[k]) for k in fields))


main(1024)
