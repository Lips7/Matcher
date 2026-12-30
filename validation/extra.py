from pathlib import Path
import csv
def verify_extra(here,check):
    check(here,'combined-cost','combined-report')
    check(here/'events','analyze','report')
    check(here/'dependencies','report','report','.')
    check(here,'paired','hold-joint26/report','hold-joint26')
    workers={r[0]:r[3] for r in csv.reader((here/'workers.tsv').open(),delimiter='\t')}
    for d in ('dependencies','hold-joint26'):
        for row in (here/d/'workers.sha256').read_text().splitlines():
            digest,file=row.split()
            assert workers[Path(file).name.removeprefix('profile-')]==digest
