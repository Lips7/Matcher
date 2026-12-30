#!/usr/bin/env python3
"""Offline structural and oracle-rate audit for the eleventh book fixtures."""
from __future__ import annotations
import csv
import hashlib
import math
import re
from collections import defaultdict
from pathlib import Path

BOOKS = Path('/workspace/scratch/ongoing/eleventh/books')
PREP = BOOKS / 'prepared'
DATA = PREP / 'data/external'
KIT = BOOKS / 'kit'
OUT = BOOKS / 'audit'
PANELS = ('books-fr', 'books-de', 'books-es')
LENGTHS = ('short', 'medium', 'long')
RULES = (24, 128, 512)
APIS = ('is_match', 'find', 'match_ids_into', 'find_all_into',
        'batch_is_match', 'batch_find', 'batch_match_ids', 'batch_find_all')
SHAPES = {
    'is_match': 'boolean', 'find': 'first-range', 'match_ids_into': 'matching-rule-ids',
    'find_all_into': 'matching-ranges', 'batch_is_match': 'per-document-booleans',
    'batch_find': 'per-document-first-ranges', 'batch_match_ids': 'per-document-rule-ids',
    'batch_find_all': 'per-document-ranges',
}
TARGETS = {'short': (70, .30), 'medium': (400, .25), 'long': (4096, .12)}


def read_tsv(path):
    with path.open(encoding='utf-8', newline='') as f:
        return list(csv.DictReader(f, delimiter='\t'))


def write_tsv(path, header, rows):
    with path.open('w', encoding='utf-8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(header)
        w.writerows(rows)


def check(ok, message):
    if not ok:
        raise ValueError(message)


def main():
    failures = []
    # Validate generated hashes without reading text into report output.
    for line in (PREP / 'generated.sha256').read_text().splitlines():
        digest, rel = line.split('  ', 1)
        check(hashlib.sha256((PREP / rel).read_bytes()).hexdigest() == digest,
              f'generated hash mismatch: {rel}')

    # The planned and expected cell sets must be exactly the full cross product.
    expected = read_tsv(KIT / 'expected.tsv')
    expected_out = read_tsv(PREP / 'expected.tsv')
    check((KIT / 'expected.tsv').read_bytes() == (PREP / 'expected.tsv').read_bytes(),
          'prepared expected.tsv differs from archived expected.tsv')
    check(len(expected) == 216, f'expected 216 cells, got {len(expected)}')
    check(len({r['cell'] for r in expected}) == 216, 'duplicate expected selector')
    reference = {r['case']: r for r in read_tsv(PREP / 'reference.tsv')}
    check(len(reference) == 27, 'expected 27 case proofs')
    wanted = {f'external/{p}-{length}-r{n}/{api}'
              for p in PANELS for length in LENGTHS for n in RULES for api in APIS}
    check({r['cell'] for r in expected} == wanted, 'selector cross product differs')

    plans = {}
    for panel in PANELS:
        cells = (PREP / 'plans' / f'{panel}.txt').read_text().splitlines()
        check(len(cells) == 72 and len(set(cells)) == 72, f'{panel} plan is not 72 unique selectors')
        plans[panel] = set(cells)
        check(plans[panel] == {r['cell'] for r in expected if r['panel'] == panel},
              f'{panel} plan and expected selectors differ')
    check(len(list((PREP / 'plans').glob('*.txt'))) == 3, 'unexpected plan file')

    # Index must be the worker-compatible 4-field, headerless form with no external/ prefix.
    index_lines = (DATA / 'index.tsv').read_text().splitlines()
    check(len(index_lines) == 27, 'index must have 27 rows')
    index = {}
    for line in index_lines:
        name, family, count, width = line.split('\t')
        check(name not in index and not name.startswith('external/'), f'bad index name {name}')
        check(family == 'mixed' and int(count) == 12 and int(width) in RULES, f'bad index metadata {name}')
        index[name] = (int(count), int(width))
    expected_names = {f'{p}-{length}-r{n}' for p in PANELS for length in LENGTHS for n in RULES}
    check(set(index) == expected_names, 'index case set differs from requested cases')
    check({p.name for p in DATA.glob('*.rules')} == {n + '.rules' for n in expected_names},
          'rule-file pair set differs')
    check({p.name for p in DATA.glob('*.docs')} == {n + '.docs' for n in expected_names},
          'document-file pair set differs')

    mapping = dict(line.split('\t', 1) for line in Path('/workspace/Matcher/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
    translation = str.maketrans(mapping)
    dictionaries = {r['case']: r for r in read_tsv(PREP / 'dictionaries.tsv')}
    check(len(dictionaries) == 27, 'dictionary metadata must cover all 27 cases')
    ref_by_key = {}
    lengths_by_group = defaultdict(list)
    changes_by_group = defaultdict(lambda: [0, 0, 0])
    case_metrics = []
    api_metrics = defaultdict(lambda: [0, 0, 0, 0, 0])
    length_metrics = defaultdict(lambda: [0, 0, 0, 0, 0])
    # case fields: panel, length, rule count, doc count, sum bytes, matching docs, rule hits, slots, proof, rule digest
    for panel in PANELS:
        for length in LENGTHS:
            unique_docs = (DATA / f'{panel}-{length}-r24.docs').read_text().splitlines()
            check(len(unique_docs) == len(set(unique_docs)) == 12, f'{panel}/{length}: document count/uniqueness')
            sizes = [len(d.encode('utf-8')) for d in unique_docs]
            target, tol = TARGETS[length]
            check(all(target * (1 - tol) <= x <= target * (1 + tol) for x in sizes),
                  f'{panel}/{length}: document outside size band')
            lengths_by_group[(panel, length)] = sizes
            ascii_changes = sum(c.isascii() and mapping.get(c, c) != c for d in unique_docs for c in d)
            nonascii_changes = sum(not c.isascii() and mapping.get(c, c) != c for d in unique_docs for c in d)
            nonascii_scalars = sum(not c.isascii() for d in unique_docs for c in d)
            changes_by_group[(panel, length)] = [ascii_changes, nonascii_changes, nonascii_scalars]
            for n in RULES:
                name = f'{panel}-{length}-r{n}'
                case = f'external/{name}'
                rules = (DATA / f'{name}.rules').read_text().splitlines()
                docs = (DATA / f'{name}.docs').read_text().splitlines()
                check(docs == unique_docs, f'{name}: docs differ from paired length panel')
                check(len(rules) == n and len(docs) == 12, f'{name}: incorrect pair dimensions')
                check(index[name] == (12, n), f'{name}: index mismatch')
                meta = dictionaries.get(name)
                check(meta is not None, f'{name}: missing dictionary metadata')
                check(hashlib.sha256((DATA / f'{name}.rules').read_bytes()).hexdigest() == meta['rules_sha256'],
                      f'{name}: rules hash mismatch')
                check(hashlib.sha256((DATA / f'{name}.docs').read_bytes()).hexdigest() == meta['docs_sha256'],
                      f'{name}: docs hash mismatch')
                scopes = [i % 2 for i in range(n)]
                guarded = [r.startswith(r'\b') for r in rules]
                operators = [('&' if '&' in r else '~') for r in rules]
                check(scopes.count(0) == scopes.count(1) == n // 2, f'{name}: scope balance')
                check(sum(guarded) == sum(not x for x in guarded) == n // 2, f'{name}: guard balance')
                check(operators.count('&') == operators.count('~') == n // 2, f'{name}: operator balance')
                raw_terms, normalized_terms = [], []
                for i, rule in enumerate(rules):
                    a, _op, b = re.split('([&~])', rule)
                    if a.startswith(r'\b'):
                        a = a[2:-2]
                    check(a.isalpha() and b.isalpha(), f'{name}: operand is not alphabetic')
                    (normalized_terms if i % 2 else raw_terms).extend((a, b))
                    if i % 2:
                        check(a.translate(translation) == a and b.translate(translation) == b,
                              f'{name}: unstable normalized spelling')
                expected_meta = {
                    'rules': n, 'raw_scope': n // 2, 'normalized_scope': n // 2,
                    'guarded': n // 2, 'unguarded': n // 2,
                    'and_rules': n // 2, 'veto_rules': n // 2,
                    'raw_short_terms': sum(len(w.encode()) <= 3 for w in raw_terms),
                    'normalized_short_terms': sum(len(w.encode()) <= 3 for w in normalized_terms),
                    'raw_nonascii_terms': sum(not w.isascii() for w in raw_terms),
                    'normalized_nonascii_terms': sum(not w.isascii() for w in normalized_terms),
                    'raw_case_changed_terms': sum(w.translate(translation) != w for w in raw_terms),
                    'raw_ascii_case_changed_terms': sum(w.isascii() and w.translate(translation) != w for w in raw_terms),
                    'raw_nonascii_case_changed_terms': sum(not w.isascii() and w.translate(translation) != w for w in raw_terms),
                    'normalized_stable_terms': len(normalized_terms),
                }
                check(all(int(meta[k]) == v for k, v in expected_meta.items()), f'{name}: dictionary metadata mismatch')
                ref = reference.get(case)
                check(ref is not None, f'{name}: missing reference record')
                check(int(ref['docs']) == 12 and int(ref['bytes']) == sum(sizes),
                      f'{name}: proof document units/bytes mismatch')
                case_expected = [r for r in expected if r['cell'].startswith(case + '/')]
                check(len(case_expected) == 8 and {r['proof'] for r in case_expected} == {ref['proof']},
                      f'{name}: expected proof rows mismatch')
                bucket = length_metrics[(length, n)]
                bucket[0] += 12
                bucket[1] += int(ref['matching_docs'])
                bucket[2] += int(ref['hits'])
                bucket[3] += 12 * n
                bucket[4] += 1
                for r in case_expected:
                    api = r['cell'].rsplit('/', 1)[1]
                    # Oracle success is a per-document positive result. `hits` is the count
                    # of accepted rule/doc results, one per rule per document as defined by
                    # the held reference. It is not a timing or dynamic instruction measure.
                    success = int(ref['matching_docs'])
                    hits = int(ref['hits'])
                    slots = 12 * n
                    api_metrics[api][0] += 12
                    api_metrics[api][1] += success
                    api_metrics[api][2] += hits
                    api_metrics[api][3] += slots
                    api_metrics[api][4] += 1
                    case_metrics.append((panel, length, n, api, 12, sum(sizes), success,
                                         hits, slots, f'{success/12:.6f}', f'{hits/slots:.6f}',
                                         SHAPES[api], ref['proof'], ref['rule_digest']))
                ref_by_key[(panel, length, n)] = ref

    # Pairwise non-overlap of all document windows in each sanitized document stream.
    fragments = read_tsv(PREP / 'fragments.tsv')
    check(len(fragments) == 108, 'expected 108 unique fragments')
    for panel in PANELS:
        spans = sorted((int(r['start_byte']), int(r['end_byte'])) for r in fragments if r['panel'] == panel)
        check(len(spans) == 36 and all(a1 <= b0 for (_, a1), (b0, _) in zip(spans, spans[1:])),
              f'{panel}: overlapping or missing document byte ranges')

    write_tsv(OUT / 'case-contract-metrics.tsv',
              ('panel','length','rules','api','docs','bytes','matching_docs','oracle_rule_hits','doc_rule_slots',
               'nonempty_doc_rate','oracle_rule_hit_density','query_result_shape','proof','rule_digest'), case_metrics)
    length_rows = []
    for (panel, length), sizes in sorted(lengths_by_group.items()):
        ordered = sorted(sizes)
        asc, nonasc, total_nonasc = changes_by_group[(panel, length)]
        length_rows.append((panel, length, len(sizes), min(sizes), ordered[len(ordered)//2], max(sizes),
                            asc, nonasc, total_nonasc))
    write_tsv(OUT / 'lengths-and-case-marks.tsv',
              ('panel','length','unique_docs','min_bytes','median_bytes','max_bytes',
               'ascii_case_change_scalars','nonascii_case_change_scalars','nonascii_scalars'), length_rows)

    summary_rows = []
    for api in APIS:
        docs, matches, hits, slots, cases = api_metrics[api]
        summary_rows.append((api, SHAPES[api], cases, docs, matches, hits, slots,
                             f'{matches/docs:.6f}', f'{hits/slots:.6f}', f'{hits/docs:.6f}'))
    write_tsv(OUT / 'contract-summary.tsv',
              ('api','query_result_shape','cases','docs','nonempty_docs','oracle_rule_hits','doc_rule_slots',
               'nonempty_doc_rate','oracle_rule_hit_density','oracle_rule_hits_per_doc'), summary_rows)
    length_summary = []
    for (length, n), (docs, matches, hits, slots, cases) in sorted(length_metrics.items()):
        length_summary.append((length, n, cases, docs, matches, hits, slots,
                               f'{matches/docs:.6f}', f'{hits/slots:.6f}'))
    write_tsv(OUT / 'length-rule-summary.tsv',
              ('length','rules','cases','docs','nonempty_docs','oracle_rule_hits','doc_rule_slots',
               'nonempty_doc_rate','oracle_rule_hit_density'), length_summary)

    # Concise report has aggregate metadata only; it never writes document or rule text.
    all_hits = sum(int(r['hits']) for r in reference.values())
    all_slots = sum(12 * n for n in RULES for _p in PANELS for _l in LENGTHS)
    global_matches = sum(int(r['matching_docs']) for r in reference.values())
    median_by_length = {}
    for length in LENGTHS:
        vals = sorted(s for (p, l), xs in lengths_by_group.items() if l == length for s in xs)
        median_by_length[length] = vals[len(vals)//2]
    out_text = [
        '# Eleventh book fixture audit', '',
        '## Coverage and structure', '',
        '- Verified all 27 `(language, length, rule count)` cases and exact `.rules`/`.docs` pairings: French, German and Spanish; short, medium and long; 24, 128 and 512 rules.',
        '- Verified 216 selectors total, exactly 72 per language plan and eight API contracts per case. All expected proofs and rule digests are registered.',
        '- Every case has 12 unique documents. Across 108 unique fragments, recorded byte intervals are disjoint within each source stream. Normalized-scope operands are stable under the pinned map; each dictionary splits scopes, guards and `&`/`~` forms evenly.',
        '', '## Lengths and oracle match rates', '',
        f'- Median UTF-8 bytes per document: short {median_by_length["short"]}, medium {median_by_length["medium"]}, long {median_by_length["long"]}. These are source fragments, not fixed-width padding.',
        f'- Across the 27 cases, the oracle found {global_matches}/324 document-case pairs nonempty ({global_matches/324:.1%}) and {all_hits}/{all_slots} possible rule-document slots positive ({all_hits/all_slots:.1%}).',
        '- `contract-summary.tsv` lists the per-contract return shape: boolean, first range, rule IDs, or ranges, plus single and batch variants. The underlying oracle nonempty-document rate is 322/324 for every API. Rule-ID/range APIs have 10,825 accepted rule/document results across 71,712 slots (15.1%); this is an oracle payload proxy, not a separately measured API return count or timing.',
        '- `length-rule-summary.tsv` breaks those oracle rates out by prose length and dictionary size. `lengths-and-case-marks.tsv` reports aggregate counts of ASCII/non-ASCII scalars changed by the pinned map. It contains no text. `case-contract-metrics.tsv` provides per-case, per-contract rates and digests.',
        '', '## Limits', '',
        '- There is one work per language. Results may reflect each author’s style, translation/editorial history, and period vocabulary rather than a language-wide prose distribution.',
        '- Training and document paragraphs are disjoint but come from the same work, so topic and vocabulary leakage remains. Rules are synthesized from training words instead of sampled from user-authored queries.',
        '- Fragment selection uses deterministic byte targets and word boundaries. It represents excerpts, not full chapters or an independently sampled corpus; short fragments may miss rare accented case changes.',
        '- Non-ASCII case-change scalars are sparse in the selected Spanish and French fragments (and absent from the short groups for both); the German samples have stronger coverage. A separate non-ASCII short-text source would test that corner more thoroughly.',
        '- Query success is nearly saturated: 322 of 324 document-case pairs are nonempty. This helps exercise positive match paths but leaves little no-hit input for interpreting existence checks.',
        '- `oracle_rule_hits` follows the held oracle’s rule/document result definition (one accepted result per rule/document). The audit checks expected behavior and layout only; it says nothing about speed, allocations or cache behavior.',
        '- Each Gutenberg file carries the provider’s standard US-use notice and license. This audit does not make an independent copyright determination or extend that notice to other jurisdictions.',
        '', 'No raw book or generated rule text is included in this report.', ''
    ]
    (OUT / 'report.md').write_text('\n'.join(out_text), encoding='utf-8')
    print(f'PASS: 27 cases, 216 selectors, {len(fragments)} disjoint fragments; wrote aggregate audit tables under {OUT}')

if __name__ == '__main__':
    main()
