"""Regenerate the held-out western expression dictionaries and API plans."""
from argparse import ArgumentParser
from collections import Counter
from hashlib import sha256
from pathlib import Path
from random import Random
import re

LANGUAGES = ('de', 'en', 'es')
LENGTHS = ('short', 'medium')
FAMILIES = ('plain', 'guarded', 'counted', 'folded')
SIZES = (16, 56, 128)
APIS = {'ids': 'match_ids_into', 'batch': 'batch_match_ids',
        'bool': 'is_match', 'all': 'find_all_into'}
SHUFFLE_SEED = 218409


def vocabulary(src, lang):
    # Reconstruct a prefix of the ordinary generator's learned ASCII words.
    # No evaluation documents or measured labels enter this selection.
    order = []
    for family, sep in [('exceptions', '~'), ('topics', '&'), ('choices', '&')]:
        for word in (src/f'{lang}-short-{family}.rules').read_text().splitlines():
            order.append(word.split(sep)[-1])
    words = list(dict.fromkeys(order))
    assert len(words) == 448 and all(re.fullmatch('[a-z]+', w) for w in words)
    return words


def expression(words, i, family):
    # Each block has four frequent terms, and four occasional partners.
    # A pair of consecutive rules covers both scopes in the external worker.
    block, residue = divmod(i, 8)
    role, normalized = divmod(residue, 2)
    start = block * 4
    a, b, c, d = words[start:start+4]
    if normalized:
        b, c = c, b
    e = words[64 + start + normalized]
    f = words[64 + start + normalized + 2]
    if family == 'folded':
        spell = str.upper if normalized else str.capitalize
        # Include changed raw keys and mixed-case alias checks in both scopes.
        a, b, f = map(spell, (a, b, f))
    if family == 'guarded':
        a, b, c, d = (rf'\b{x}\b' for x in (a, b, c, d))
    if family == 'counted':
        if role == 1:
            # A term with upper bound 1 vetoes the second occurrence.
            return f'{b}&{a}{{0,1}}'
        if role == 0:
            a += '{2,}'
        elif role == 2:
            b += '{2,}'
    return (f'{a}&{e}', f'{b}~{a}', f'{a}|{c}&{b}', f'{d}~{f}')[role]


def validate(rules, family):
    n = len(rules)
    assert len(set(rules)) == n
    term = r'(?:[a-zA-Z]+|\\b[a-zA-Z]+\\b)(?:\{(?:2,|0,1)\})?'
    for rule in rules:
        assert re.fullmatch(rf'{term}(?:\|{term})?[&~]{term}', rule), rule
    flags = {'veto': '~', 'conj': '&', 'alt': '|', 'guard': r'\b', 'count': '{2,}'}
    columns = {'raw': n//2, 'normalize': n//2}
    for label, mark in flags.items():
        columns[label] = sum(mark in r for r in rules)
    columns['case_changed'] = sum(not r.islower() for r in rules)
    assert all('{' not in r.partition('~')[2] for r in rules)
    columns['counted_veto'] = sum(r.endswith('{0,1}') for r in rules)
    columns['veto'] += columns['counted_veto']
    columns['conj'] -= columns['counted_veto']
    columns['count'] += columns['counted_veto']
    assert columns['veto'] == columns['conj'] == n//2
    assert columns['alt'] == n//4
    assert columns['guard'] == (n if family == 'guarded' else 0)
    assert columns['count'] == (3*n//4 if family == 'counted' else 0)
    assert columns['counted_veto'] == (n//4 if family == 'counted' else 0)
    assert columns['case_changed'] == (n if family == 'folded' else 0)
    for scope in (0, 1):
        counts = Counter(w for r in rules[scope::2] for w in
                         re.findall('[a-zA-Z]+', r.replace(r'\b', '')))
        assert 1 in counts.values() and max(counts.values()) >= 2
        columns[('raw_shared', 'normalize_shared')[scope]] = sum(c>1 for c in counts.values())
    return columns


def generate(source, root):
    src = source / 'external'
    dst = root / 'data/external'
    dst.mkdir(parents=True, exist_ok=True)
    plans = root / 'plans'
    plans.mkdir(exist_ok=True)
    checks, rows, audit = [], [], []
    jobs = {label: [] for label in APIS}
    def write(path, data):
        if not isinstance(data, bytes):
            data = ('\n'.join(data) + '\n').encode()
        path.write_bytes(data)
        checks.append(f'{sha256(data).hexdigest()}  {path.relative_to(root)}')

    for lang in LANGUAGES:
        words = vocabulary(src, lang)
        for family in FAMILIES:
            bank = [expression(words, i, family) for i in range(max(SIZES))]
            for n in SIZES:
                rules = bank[:n]
                metrics = validate(rules, family)
                for length in LENGTHS:
                    case = f'{lang}-{length}-blind-{family}{n}'
                    assert re.fullmatch('[a-zA-Z0-9-]+', case)
                    docs = (src/f'{lang}-{length}-topics.docs').read_bytes()
                    texts = docs.decode('utf-8').splitlines()
                    assert len(texts) == {'short': 127, 'medium': 75}[length] and all(texts)
                    assert docs.count(b'\n') == len(texts)
                    write(dst/f'{case}.docs', docs)
                    write(dst/f'{case}.rules', rules)
                    rows.append(f'{case}\tmixed\t{len(texts)}\t{n}')
                    if not audit:
                        audit.append('\t'.join(['case', 'docs', 'rules', *metrics]))
                    audit.append('\t'.join(map(str,[case,len(texts),n,*metrics.values()])))
                    for tag, api in APIS.items():
                        jobs[tag].append(f'external/{case}/{api}')
    write(dst/'index.tsv', rows)
    write(root/'validation.tsv', audit)
    for ordinal, (tag, cases) in enumerate(jobs.items()):
        assert len(cases) == len(set(cases)) == 72
        Random(SHUFFLE_SEED + ordinal).shuffle(cases)
        write(plans/f'blind-{tag}.txt', cases)
    (root/'blind.sha256').write_text('\n'.join(checks)+'\n')
    print(f'{len(rows)} mixed dictionaries, {sum(map(len,jobs.values()))} API cells')


if __name__ == '__main__':
    parser = ArgumentParser(description=__doc__)
    parser.add_argument('source', type=Path, help='ordinary directory containing external/')
    parser.add_argument('output', type=Path, nargs='?', default=Path(__file__).resolve().parent)
    args = parser.parse_args()
    generate(args.source, args.output)
