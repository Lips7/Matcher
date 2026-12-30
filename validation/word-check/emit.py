"""Keep the initial oracle and require identical source, rules and rule digest before replacing its expected proof."""
from pathlib import Path
import csv
root=Path(__file__).resolve().parent.parent
def rows(p):return {r['case']:r for r in csv.DictReader(p.open(),delimiter='\t')}
old=rows(root/'label-fixed/reference.tsv')
updated=rows(root/'word-check/corrected.tsv')
assert updated.keys()==old.keys() and len(old)==36
for k,r in old.items():
    assert all(updated[k][f]==r[f] for f in ['case','docs','bytes','rules_sha256','docs_sha256','rule_digest'])
assert sum(old[k]!=updated[k] for k in updated)==9
print('panel\tcell\tunits_per_pass\tproof')
for row in csv.DictReader((root/'held-labels/expected.tsv').open(),delimiter='\t'):
    k=row['cell'].rsplit('/',1)[0]
    assert row['proof']==old[k]['proof']
    print(row['panel'],row['cell'],row['units_per_pass'],updated[k]['proof'],sep='\t')
