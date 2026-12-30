#!/usr/bin/env python3
"""Load every share plan cell through the paired profile worker with zero passes."""
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent
DATA = ROOT / 'data'


def verify_manifest() -> None:
    for line in (ROOT / 'share.sha256').read_text().splitlines():
        digest, rel = line.split()
        if sha256((ROOT / rel).read_bytes()).hexdigest() != digest:
            raise ValueError(f'checksum mismatch: {rel}')


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit('usage: verify-load.py /path/to/profile-on-polish')
    verify_manifest()
    index = {}
    for row in (DATA / 'external/index.tsv').read_text().splitlines():
        name, kind, docs, rules = row.split('\t')
        index[name] = (kind, int(docs), int(rules))
    loaded = 0
    proof_rows = ['plan\tcell\tworker_output']
    for plan in ('share-ids.txt', 'share-batch.txt'):
        api_for_plan = 'match_ids_into' if plan == 'share-ids.txt' else 'batch_match_ids'
        for cell in (ROOT / 'plans' / plan).read_text().splitlines():
            prefix, api = cell.rsplit('/', 1)
            name = prefix.removeprefix('external/')
            if api != api_for_plan or name not in index:
                raise ValueError(f'invalid plan cell: {cell}')
            kind, docs, _rules = index[name]
            result = subprocess.run(
                [sys.argv[1], f'external/{name}', api, '--paired'],
                cwd=ROOT,
                env={**__import__('os').environ, 'MATCHER_BENCH_DATA': str(DATA)},
                text=True,
                input='0\n',
                capture_output=True,
                check=False,
            )
            lines = result.stdout.splitlines()
            if result.returncode or len(lines) != 2 or lines[0] != 'ready' or not re.fullmatch(
                rf'{docs} [0-9a-f]{{16}}', lines[1]
            ):
                raise RuntimeError(f'{cell}: rc={result.returncode}, out={result.stdout!r}, err={result.stderr!r}')
            proof_rows.append(f'{plan}\t{cell}\t{lines[1]}')
            loaded += 1
    (ROOT / 'load-verification.tsv').write_text('\n'.join(proof_rows) + '\n')
    print(f'verified {loaded} plan cells (zero passes); wrote load-verification.tsv')


if __name__ == '__main__':
    main()
