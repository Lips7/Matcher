"""Reproduce static source counts in alternate.md using the staged fixture panels.

Run python3 utfkey-counts.py in this workspace, or set --scratch and --mapping.
No matcher or benchmark binaries are needed.
"""

from argparse import ArgumentParser
from collections import Counter
from pathlib import Path

parser = ArgumentParser(description=__doc__)
parser.add_argument('--scratch', type=Path, default=Path('/workspace/scratch'))
parser.add_argument('--mapping', type=Path,
                    default=Path('/workspace/Matcher/matcher_rs/process_map/NORMALIZE.txt'))
args = parser.parse_args()
keys = {line.split('\t', 1)[0].encode()
        for line in args.mapping.read_text(encoding='utf8').split('\n') if line}
keys = {key for key in keys if len(key) > 1}
coarse = {(key[0], (key[1] & 63) >> 3) for key in keys}
pairs = {key[:2] for key in keys}
third = {key[:2] for key in keys if len(key) == 3}
fourth = {key[:2] for key in keys if len(key) == 4}
print('non_ascii_keys leaders 3_byte_rows 4_byte_rows')
print(len(keys), len({key[0] for key in keys}), len(third), len(fourth))
print('panel length docs ascii leaders coarse pair key_docs')
for panel, path in [('ordinary', 'horizon/scope-log/ordinary'),
                    ('novel', 'continuum/unstable/novel'),
                    ('natural', 'rethink/mine/compounds')]:
    root = args.scratch / path / 'external'
    docs = {}
    for row in (root / 'index.tsv').read_text(encoding='utf8').splitlines():
        case, family, count, _ = row.split()
        if family != 'mixed':
            continue
        lang, length, _ = case.split('-', 2)
        if length not in ('short', 'medium'):
            continue
        texts = (root / (case + '.docs')).read_text(encoding='utf8').splitlines()
        # Each rule family sees the same input within a language and size.
        assert len(texts) == int(count), (case, len(texts), count)
        assert texts == docs.setdefault((lang, length), texts), case
    for length in ('short', 'medium'):
        total = Counter()
        for (_, size), rows in docs.items():
            if size != length:
                continue
            for text in rows:
                total['docs'] += 1
                total['ascii'] += text.isascii()
                for ch in text:
                    if ch.isascii():
                        continue
                    key = ch.encode()
                    total['leaders'] += 1
                    total['coarse'] += (key[0], (key[1] & 63) >> 3) in coarse
                    total['pair'] += key[:2] in pairs
                    if key in keys:
                        total['key_docs'] += 1
                        break
        print(panel, length, *(total[f] for f in 'docs ascii leaders coarse pair key_docs'.split()))
