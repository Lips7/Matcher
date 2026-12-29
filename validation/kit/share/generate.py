#!/usr/bin/env python3
"""Build shared-term mixed-scope ID controls from ordinary train-derived words."""
from argparse import ArgumentParser
from hashlib import sha256
from pathlib import Path
from random import Random
import re

LANGUAGES = ('de', 'en', 'es')
SIZES = (32, 128, 512)
SHUFFLE_SEEDS = {'ids': 59311, 'batch': 59312}


def vocabulary(source: Path, lang: str) -> list[str]:
    """Use the same source-only learned order as fourth/blind2/generate.py."""
    external = source / 'external'
    order = []
    for family, sep in [('exceptions', '~'), ('topics', '&'), ('choices', '&')]:
        path = external / f'{lang}-short-{family}.rules'
        for line in path.read_text().splitlines():
            order.append(line.split(sep)[-1])
    words = list(dict.fromkeys(order))
    assert len(words) == 448 and all(re.fullmatch('[a-z]+', word) for word in words)
    return words


def rules_for(words: list[str], n: int) -> list[str]:
    shared, veto, *pool = words
    assert len(pool) == 446
    rules = []
    for i in range(n):
        left = pool[i % len(pool)]
        # The second pass uses a different offset, giving 512 unique pairs
        # while keeping both words drawn from the same training vocabulary.
        right = pool[(i + 1 + i // len(pool)) % len(pool)]
        rule = rf'\b{shared}\b&{left}&{right}~\b{veto}\b'
        rules.append(rule)
    assert len(set(rules)) == n
    assert all(r.count(r'\b') == 4 and '&' in r and '~' in r for r in rules)
    return rules


def tree_files(root: Path):
    return sorted(path for path in root.rglob('*') if path.is_file())


def write_manifest(root: Path) -> None:
    rows = []
    for path in sorted(path for subdir in ('data', 'plans') for path in (root / subdir).rglob('*') if path.is_file()):
        rows.append(f'{sha256(path.read_bytes()).hexdigest()}  {path.relative_to(root).as_posix()}')
    (root / 'share.sha256').write_text('\n'.join(rows) + '\n')


def generate(source: Path, output: Path) -> None:
    source = source.resolve()
    output.mkdir(parents=True, exist_ok=True)
    external = output / 'data/external'
    plans = output / 'plans'
    external.mkdir(parents=True, exist_ok=True)
    plans.mkdir(parents=True, exist_ok=True)
    index = []
    jobs = {'ids': [], 'batch': []}
    for lang in LANGUAGES:
        words = vocabulary(source, lang)
        shared, veto = words[:2]
        docs = (source / 'external' / f'{lang}-short-topics.docs').read_bytes()
        assert docs.count(b'\n') == 127 and docs.endswith(b'\n')
        assert len(set(docs.decode('utf-8').splitlines())) == 127
        for n in SIZES:
            name = f'{lang}-short-share-{n}'
            rules = rules_for(words, n)
            (external / f'{name}.docs').write_bytes(docs)
            (external / f'{name}.rules').write_text('\n'.join(rules) + '\n')
            index.append(f'{name}\tmixed\t127\t{n}')
            # Scope assignment in the mixed external runner alternates raw and
            # NORMALIZE rules; each shared positive/veto appears in both scopes.
            for scope in (rules[::2], rules[1::2]):
                assert len(scope) == n // 2
                assert all(rf'\b{shared}\b' in rule and rf'\b{veto}\b' in rule for rule in scope)
            jobs['ids'].append(f'external/{name}/match_ids_into')
            jobs['batch'].append(f'external/{name}/batch_match_ids')
    (external / 'index.tsv').write_text('\n'.join(index) + '\n')
    for tag, cells in jobs.items():
        Random(SHUFFLE_SEEDS[tag]).shuffle(cells)
        (plans / f'share-{tag}.txt').write_text('\n'.join(cells) + '\n')
    write_manifest(output)
    print(f'{len(index)} dictionaries; {len(jobs["ids"])} ID cells; {len(jobs["batch"])} batch cells')


if __name__ == '__main__':
    parser = ArgumentParser(description=__doc__)
    parser.add_argument('ordinary', type=Path, help='ordinary directory containing external/')
    parser.add_argument('output', type=Path, nargs='?', default=Path(__file__).resolve().parent)
    args = parser.parse_args()
    generate(args.ordinary, args.output)
