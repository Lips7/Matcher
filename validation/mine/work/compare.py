"""Subtract fixed startup with identical two-digit pass counts."""
from pathlib import Path
root=Path(__file__).resolve().parent
for x in sorted(root.glob('*-horizon-char-tail-10.log')):
    name=x.name.removesuffix('-horizon-char-tail-10.log')
    def per_pass(tag):
        def events(p):
            path=root/f'{name}-{tag}-{p}.log'
            return next(tuple(map(int,row.split()[1:])) for row in path.read_text().splitlines() if row.startswith('totals:'))
        return [(b-a)/20 for a,b in zip(events(10),events(30))]
    try:
        a,b=per_pass('horizon-char-tail'),per_pass('rethink-direct')
    except (FileNotFoundError, StopIteration):
        continue
    print(name)
    for c,i in [('Ir',0),('Dr',1),('Dw',2),('I1mr',3),('D1mr',4),('D1mw',5),('Bc',9),('Bcm',10),('Bi',11),('Bim',12)]:
        print(f' {c:<5s} {a[i]:11.2f} {b[i]:11.2f} {b[i]-a[i]:+11.2f}')
