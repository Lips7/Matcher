#!/usr/bin/env python3
"""Create paired single-condition and compound matcher benchmark inputs."""
from __future__ import annotations

import csv
import hashlib
import importlib.util
import re
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OLD = Path('/workspace/scratch/ongoing/fourteenth/more-prose')
REPO = Path('/workspace/Matcher')
OUT = ROOT / 'data' / 'external'
SPECS = (('fr', 'short'), ('fr', 'medium'), ('de', 'short'),
         ('de', 'medium'), ('es', 'short'), ('es', 'medium'))
DICTS = ('main', 'rare')
STRUCTURES = ('compound', 'single')
APIS = ('is_match', 'find', 'match_ids_into', 'find_all_into',
        'batch_is_match', 'batch_find', 'batch_match_ids', 'batch_find_all')
SEED = 0xcbf29ce484222325


def sha(blob: bytes | str) -> str:
    if isinstance(blob, str):
        blob = blob.encode('utf-8')
    return hashlib.sha256(blob).hexdigest()


def table(path: Path, rows) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open('w', encoding='utf-8', newline='') as f:
        csv.writer(f, delimiter='\t', lineterminator='\n').writerows(rows)


def load_book_model():
    path = Path(__file__).resolve().parents[2] / 'books/kit/generate.py'
    spec = importlib.util.spec_from_file_location('crossed_book_model', path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def split_rule(rule: str):
    # Existing corpus rules have exactly one top-level & or ~. Pipes are
    # alternatives inside a positive condition, as confirmed in syntax/mod.rs.
    m = re.fullmatch(r'(.*?)(&|~|\|)(.*)', rule)
    if not m:
        raise ValueError(f'unexpected r128 rule: {rule!r}')
    left, op, right = m.groups()
    guarded = left.startswith(r'\b')
    if guarded:
        if not left.endswith(r'\b'):
            raise ValueError(f'malformed guarded term: {rule!r}')
        left = left[2:-2]
    if not left.isalpha() or not right.isalpha() or left == right:
        raise ValueError(f'unsupported rule terms: {rule!r}')
    return left, guarded, op, right


def rule_hits(rule: str, ordinal: int, docs: list[str], mapping, model):
    left, guarded, op, right = split_rule(rule)
    normalized = ordinal % 2 == 1
    output = []
    for doc in docs:
        v = model.view(doc, mapping) if normalized else model.view(doc, {})
        a = model.first(v, left, guarded)
        b = model.first(v, right)
        if op == '&':
            hit = (a is not None and b is not None,
                   (min(a[0], b[0]), max(a[1], b[1])) if a and b else None)
        elif op == '|':
            hit = (a is not None or b is not None, a if a is not None else b)
        else:
            hit = (a is not None and b is None, a if a and b is None else None)
        output.append(hit)
    return output


def proof(rules, docs, mapping, model):
    result = SEED
    byte_count = hits = matching = 0
    for doc in docs:
        encoded = doc.encode('utf-8')
        byte_count += len(encoded)
        result = model.fold(result, model.u64(len(encoded)) + encoded)
        found = []
        for rid, rule in enumerate(rules):
            hit, interval = rule_hits(rule, rid, [doc], mapping, model)[0]
            if hit:
                # The pair model hashes semantic hits by rule ID and span.
                found.append((rid, interval))
        matching += bool(found)
        hits += len(found)
        for rid, (start, end) in found:
            result = model.fold(result, struct.pack('<IQQ', rid, start, end))
    return byte_count, matching, hits, f'{result:016x}'


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    model = load_book_model()
    norm = (REPO / 'matcher_rs/process_map/NORMALIZE.txt').read_bytes()
    mapping = dict(line.split('\t', 1) for line in norm.decode().splitlines())
    index = []
    pairs = [('pair', 'docs_sha256', 'compound_rules_sha256',
              'single_rules_sha256', 'dictionary_source_sha256',
              'document_count', 'compound_hits', 'compound_matching_docs',
              'compound_hit_rate', 'single_hits', 'single_matching_docs',
              'single_hit_rate', 'single_contains_compound',
              'compound_contains_single', 'rule_pairs', 'ampersands_replaced')]
    generated = []
    for lang, length in SPECS:
        for dictionary in DICTS:
            base = f'more-{lang}-{length}-{dictionary}-r128'
            docs_path = OLD / 'data/external' / f'{base}.docs'
            rules_path = OLD / 'data/external' / f'{base}.rules'
            docs_blob, rules_blob = docs_path.read_bytes(), rules_path.read_bytes()
            docs = docs_blob.decode('utf-8').splitlines()
            source_rules = rules_blob.decode('utf-8').splitlines()
            if len(source_rules) != 128:
                raise ValueError(f'{base}: expected 128 rules')
            for ordinal, rule in enumerate(source_rules):
                split_rule(rule)
                if ordinal % 2 != 1 and rule != rule.lower():
                    # Raw parity remains observable; no rewriting is performed.
                    pass
            single_rules = [r.replace('&', '|') for r in source_rules]
            if any('~' in a and a != b for a, b in zip(source_rules, single_rules)):
                raise ValueError('veto rule changed')
            if sum(a.count('&') for a in source_rules) != sum(
                    b.count('|') - a.count('|') for a, b in zip(source_rules, single_rules)):
                raise ValueError('replacement count mismatch')
            pair_name = f'x{lang}-{length}-{dictionary}'
            stats = {}
            for structure, rules in (('compound', source_rules), ('single', single_rules)):
                suffix = 'Single128' if structure == 'single' else 'Compound128'
                name = f'{pair_name}{suffix}'
                path = OUT / f'{name}.rules'
                if structure == 'compound':
                    path.write_bytes(rules_blob)
                else:
                    path.write_text('\n'.join(rules) + '\n', encoding='utf-8')
                generated.append(path)
                doc_out = OUT / f'{name}.docs'
                doc_out.write_bytes(docs_blob)
                generated.append(doc_out)
                index.append((name, 'mixed', len(docs), len(rules)))
                per_rule = [rule_hits(rule, i, docs, mapping, model)
                            for i, rule in enumerate(rules)]
                stats[structure] = per_rule
            comp, sing = stats['compound'], stats['single']
            subset = superset = True
            for rid in range(128):
                for i in range(len(docs)):
                    ch, sh = comp[rid][i][0], sing[rid][i][0]
                    subset &= (not ch or sh)
                    superset &= (not sh or ch)
            if not subset:
                raise ValueError(f'{pair_name}: single rules do not contain compound hits')
            c_hits = sum(hit for row in comp for hit, _ in row)
            s_hits = sum(hit for row in sing for hit, _ in row)
            c_docs = sum(any(comp[r][i][0] for r in range(128)) for i in range(len(docs)))
            s_docs = sum(any(sing[r][i][0] for r in range(128)) for i in range(len(docs)))
            pairs.append((pair_name, sha(docs_blob), sha(rules_blob),
                          sha(('\n'.join(single_rules) + '\n').encode()),
                          sha(rules_blob), len(docs), c_hits, c_docs,
                          f'{c_docs / len(docs):.8f}', s_hits, s_docs,
                          f'{s_docs / len(docs):.8f}', 'yes',
                          'yes' if superset else 'no', 128,
                          sum(r.count('&') for r in source_rules)))
    index_path = OUT / 'index.tsv'
    table(index_path, index)
    generated.append(index_path)
    pairs_path = ROOT / 'pair-audit.tsv'
    table(pairs_path, pairs)
    manifest = ROOT / 'generated.sha256'
    lines = [f'{sha(p.read_bytes())}  {p.relative_to(ROOT)}'
             for p in sorted(generated) if p.parent == OUT]
    manifest.write_text('\n'.join(lines) + '\n', encoding='utf-8')


if __name__ == '__main__':
    main()
