"""Walk the two recorded function disassemblies for the known one- and two-byte paths.

No timers or counters. These counts assume success of every bounds check.
Visited prefixes start with a two-byte letter. All ASCII has a zero label.
Two-byte characters may have a zero or nonzero label. Hits end in two bytes.
"""
import argparse
import csv
from pathlib import Path

ROOT = Path(__file__).resolve().parent

# Replayed through the first reported end or EOF by seventh/lit7-controls.py.
# See also eighth/layout/README.md. Columns are documents, two-byte in alphabet,
# two-byte outside alphabet, ASCII outside alphabet, hits.
COUNTS = {'varied': (24, 3030, 0, 810, 18), 'varied-holdout': (24, 3008, 0, 812, 18),
          'bg-short-rank512n1024': (120, 2009, 4, 396, 84)}

# Hex instruction offsets, both endpoints inclusive. Sequence of ranges per path.
# The loop-head check runs AFTER every non-reporting scalar, including the last
# scalar on the EOF path. The report path contains its own complete return.
PATHS = {
    'proof8': {
        'prefix': '0-22',
        'continue': '30-3c',
        'letter': '42-4a 60-70 ad-c7 f0-10b',
        'other': '42-4a 60-70 ad-c7 f0-f7',
        'ascii': '42-5a f0-f7',
        'hit': '111-13a 14c-153 157-15f',
        'eof': '155-15f',
    },
    'offset8': {
        'prefix': '0-22',
        'continue': '30-36',
        'letter': '3c-43 60-73 b9-cf 100-11c',
        'other': '3c-43 60-73 b9-cf 100-107',
        'ascii': '3c-53 100-107',
        'hit': '122-14c',
        'eof': '141-14c',
    },
}


def counts(name):
    lines = (ROOT / f'{name}.asm').read_text().splitlines()
    with (ROOT / 'runs' / f'{name}.tsv').open() as source:
        first = next(csv.DictReader(source, delimiter='\t'))
    if (first['file'] != 'profile-0' or first['sha256'] != lines[0].split()[1]
            or first['address'] != lines[1].split()[1] or first['size'] != lines[1].split()[3]):
        raise ValueError('disassembly and measured worker differ')
    asm = {int(row.split()[0],16): row.split()[1] for row in lines[2:]}
    addresses = list(asm)
    result = {}
    for key, ranges in PATHS[name].items():
        path = []
        for span in ranges.split():
            lo, hi = (int(x,16) for x in span.split('-'))
            path += addresses[addresses.index(lo):addresses.index(hi)+1]
        jumps = [asm[p] for p in path if asm[p].startswith('j')]
        result[key] = len(path), len(jumps), sum(j != 'jmp' for j in jumps)
    return result


def units(cost, docs, letters, other, ascii_count, hits):
    return sum(n * cost[key] for key,n in {
        'prefix': docs, 'letter': letters, 'other': other, 'ascii': ascii_count,
        'continue': letters + other + ascii_count - hits, 'hit': hits, 'eof': docs - hits,
    }.items())


def check_bg(folder):
    # The external runner reads one literal or document per line.
    name = 'bg-short-rank512n1024'
    rules = (folder / (name + '.rules')).read_text().splitlines()
    docs = (folder / (name + '.docs')).read_text().splitlines()
    leads = {w.encode()[0] for w in rules}
    alphabet = set(''.join(rules))
    letters = other = ascii_count = hits = 0
    for doc in docs:
        start = next(i for i,c in enumerate(doc) if c.encode()[0] in leads)
        end = min((i + len(w) for w in rules if (i := doc.find(w)) >= 0), default=None)
        if end is not None:
            if len(doc[end-1].encode()) != 2:
                raise ValueError('unexpected hit width')
            hits += 1
        for ch in doc[start:end]:
            if len(ch.encode()) == 2:
                letters += ch in alphabet
                other += ch not in alphabet
            elif ch.isascii() and ch not in alphabet:
                ascii_count += 1
            else:
                raise ValueError('unmodeled character')
    if (len(docs), letters, other, ascii_count, hits) != COUNTS[name]:
        raise ValueError('different Bulgarian corpus')


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--bg-root', type=Path, help='check against the original external directory')
args = parser.parse_args()
if args.bg_root:
    check_bg(args.bg_root)
paths = {name: counts(name) for name in PATHS}
for i, event in enumerate(('instructions', 'jumps_including_unconditional_excluding_ret', 'conditional_branches')):
    print(event, *paths)
    for key in paths['proof8']:
        print(key, *(p[key][i] for p in paths.values()))
    for corpus, stats in COUNTS.items():
        a, b = [units({k:v[i] for k,v in p.items()}, *stats) for p in paths.values()]
        print(corpus, a, b, f'{b/a-1:+.2%}')
