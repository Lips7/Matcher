#!/usr/bin/env python3
"""Aggregate normalized-scalar coverage for natural mixed external rule cases."""
from collections import defaultdict
from pathlib import Path
import re
import sys
import unicodedata

ROOT = Path('/workspace/scratch/rethink/mine/compounds/external')
MAP_PATH = Path('/workspace/Matcher/matcher_rs/process_map/NORMALIZE.txt')
OUT = Path('/workspace/scratch/axiom/cases/metrics.txt')

mapping = {}
for line in MAP_PATH.read_text(encoding='utf-8').splitlines():
    fields = line.split('\t')
    if len(fields) == 2:
        mapping[fields[0]] = fields[1]

# Rule syntax in challenge.py: \b literal boundaries, &, ~, and {2,}.
def rule_literals(rule):
    # Keep literal letters, marks and numbers; discard regex/compound syntax.
    return ''.join(ch for ch in rule if unicodedata.category(ch)[0] in 'LMN')

def normalize_char(ch):
    return mapping.get(ch, ch)

def analyze_docs(path, alphabet):
    rows = path.read_text(encoding='utf-8').splitlines()
    raw = fused = nonbmp = 0
    for doc in rows:
        saw_raw = saw_fused = False
        for ch in doc:
            if ord(ch) > 0xffff:
                pass
            out = normalize_char(ch)
            if out != ch:
                saw_raw = True
                if out and any(c in alphabet for c in out):
                    if len(out.encode('utf-8')) != len(ch.encode('utf-8')) or len(out) != 1:
                        saw_fused = True
        if saw_raw:
            raw += 1
        if saw_fused:
            fused += 1
        if any(ord(ch) > 0xffff for ch in doc):
            nonbmp += 1
    return len(rows), raw, fused, nonbmp

# Each case has identical rule variants across three document sizes. The odd
# rules are the normalized half of the mixed family in suite/external.rs.
records = []
for rules_path in sorted(ROOT.glob('*.rules')):
    name = rules_path.stem
    match = re.fullmatch(r'([a-z]{2})-(short|medium|long)-(head|tail)(128|512|2048)', name)
    if not match:
        continue
    lang, size, rank, count = match.groups()
    lines = rules_path.read_text(encoding='utf-8').splitlines()
    alphabet = set()
    for i, rule in enumerate(lines):
        if i % 2 == 1:
            for ch in rule_literals(rule):
                alphabet.update(normalize_char(ch))
    docs_path = ROOT / f'{name}.docs'
    n, raw, fused, nonbmp = analyze_docs(docs_path, alphabet)
    records.append((lang, int(count), rank, size, n, raw, fused, nonbmp))

# Add the optional unseen language and novel external suites.
for suite in ('language', 'novel'):
    suite_root = Path(f'/workspace/scratch/continuum/unstable/{suite}/external')
    for rules_path in sorted(suite_root.glob('*.rules')):
        name = rules_path.stem
        fields = name.split('-')
        lang, size = fields[0], fields[1]
        lines = rules_path.read_text(encoding='utf-8').splitlines()
        alphabet = set()
        for i, rule in enumerate(lines):
            if i % 2 == 1:
                for ch in rule_literals(rule):
                    alphabet.update(normalize_char(ch))
        n, raw, fused, nonbmp = analyze_docs(suite_root / f'{name}.docs', alphabet)
        digits = re.findall(r'\d+', fields[-1])
        count = int(digits[-1]) if digits else len(lines)
        rank = fields[2] if suite == 'language' else 'mixed'
        records.append((suite + ':' + lang, count, rank, size, n, raw, fused, nonbmp))

# One row per language/rule-count/rank, with short/medium/long document count
# and coverage rates. Raw document text and rule words are never written.
with OUT.open('w', encoding='utf-8') as f:
    f.write('language rules rank size docs raw_change_docs raw_pct fused_docs fused_pct non_bmp_docs\n')
    for lang, count, rank, size, n, raw, fused, nonbmp in records:
        f.write(f'{lang} {count} {rank} {size} {n} {raw} {100*raw/n:.2f} {fused} {100*fused/n:.2f} {nonbmp}\n')
    f.write('\naggregate_by_language_size\n')
    f.write('language size cases docs raw_change_docs raw_pct fused_docs fused_pct non_bmp_docs\n')
    ag = defaultdict(lambda: [0, 0, 0, 0, 0])
    for lang, count, rank, size, n, raw, fused, nonbmp in records:
        a = ag[(lang, size)]
        a[0] += 1; a[1] += n; a[2] += raw; a[3] += fused; a[4] += nonbmp
    for (lang, size), (cases, docs, raw, fused, nonbmp) in sorted(ag.items()):
        f.write(f'{lang} {size} {cases} {docs} {raw} {100*raw/docs:.2f} {fused} {100*fused/docs:.2f} {nonbmp}\n')
print(f'wrote {OUT} with {len(records)} aggregate cells')
