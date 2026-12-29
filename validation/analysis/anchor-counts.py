"""Reproduce the static anchor model in alternate.md, restricted to those fixtures.

This is a source-level opportunity count. It normalizes both scopes, retains rule
parity for omitted checks, and ignores guards, occurrence counts and early exits.
"""
import argparse
import re
from collections import Counter, defaultdict
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--scratch', type=Path, default=Path('/workspace/scratch'))
parser.add_argument('--mapping', type=Path,
                    default=Path('/workspace/Matcher/matcher_rs/process_map/NORMALIZE.txt'))
args = parser.parse_args()
mapping = str.maketrans(dict(line.split('\t', 1) for line in
                             args.mapping.read_text(encoding='utf8').split('\n') if line))


def members(group):
    return tuple(re.sub(r'\{[^}]+\}$', '', w).replace(r'\b', '').translate(mapping)
                 for w in group.split('|'))


def parse(line):
    positive, *vetoes = line.split('~')
    assert '{0,' not in line
    return [members(term) for term in positive.split('&')], [members(v) for v in vetoes]


def analyze(root, case, mode, stats):
    rules = [parse(line) for line in (root / (case + '.rules')).read_text().splitlines()]
    freq = Counter(w for pos, vetoes in rules for group in pos + vetoes for w in group)

    def weight(group):
        return max(freq[w] for w in group), len(group), -min(len(w.encode()) for w in group)

    choices = [min(pos, key=weight) for pos, _ in rules]
    indexed = {w for choice in choices for w in choice}
    stats.update(cases=1, full=len(freq), retained=len(indexed))
    if mode != 'western':
        return
    omitted = defaultdict(set)
    for i, ((pos, vetoes), choice) in enumerate(zip(rules, choices)):
        for w in choice:
            omitted[w].update((i % 2, t) for group in pos + vetoes for t in group
                              if t not in indexed)
    for doc in (root / (case + '.docs')).read_text().splitlines():
        text = doc.translate(mapping)
        hits = {w for w in freq if w in text}
        selected = hits & indexed
        checks = {t for w in selected for t in omitted[w]}
        stats.update(rows=1, no_trigger=int(not selected), no_term=int(not hits),
                     extra_negative=int(bool(hits) and not selected),
                     multiple_checks=int(len(checks) > 1))


stats = defaultdict(Counter)
for folder in ('flow/data', 'flow/confirm-log/work/data', 'horizon/hold/data',
               'rethink/mine/compounds'):
    mode = 'natural-head' if folder.startswith('rethink') else 'western'
    root = args.scratch / folder / 'external'
    for row in (root / 'index.tsv').read_text().splitlines():
        case, family, _, _ = row.split()
        if family != 'mixed':
            continue
        _, size, shape = case.split('-', 2)
        if mode == 'western' and size in ('short', 'medium') and shape.startswith('mixed'):
            analyze(root, case, mode, stats[mode, size])
        if mode == 'natural-head' and size == 'medium' and shape.startswith('head'):
            analyze(root, case, mode, stats[mode, size])

fields = 'cases full retained rows no_trigger no_term extra_negative multiple_checks'.split()
print('panel length', *fields)
for (name, size), counts in sorted(stats.items()):
    print(name, size, *(counts.get(field, '-') for field in fields))
