"""Independent raw-row check and post hoc omissions, with no timing reruns."""
import csv
import math
from pathlib import Path
from statistics import mean, median

ROOT = Path(__file__).resolve().parent
DATA = ROOT / 'runs'
STAGES = ('aa', 'ordinary', 'r0', 'r16', 'r32', 'r48')
PHASES = STAGES[2:]


def get_ratios():
    cells, seen, logs = {}, {}, {}
    with (ROOT / 'panel.tsv').open() as f:
        for panel, group, case in csv.reader(f, delimiter='\t'):
            for api in ('find', 'is_match'):
                cells[case + '/' + api] = (panel, group)
    if len(cells) != 36:
        raise ValueError('incomplete panel')
    for panel in sorted({p for p, _ in cells.values()}):
        expected = [k for k,(p,_) in cells.items() if panel == p]
        for stage in STAGES:
            with (DATA / f'{panel}-{stage}.tsv').open() as f:
                rows = list(csv.DictReader(f, delimiter='\t'))
            if len(rows) != 48 * len(expected):
                raise ValueError('incomplete sample')
            for index, key in enumerate(expected):
                data = rows[48*index:48*(index+1)]
                costs = []
                for i in range(12):
                    block = data[4*i:4*i+4]
                    sides = '1001' if (i//4 + i) % 2 else '0110'
                    for slot, row in enumerate(block):
                        signature = row['proof'], int(row['units_per_pass'])
                        if (row['cell'] != key or row['cpu'] != '2' or
                                int(row['slot']) != slot or row['side'] != sides[slot]
                                or int(row['block']) != i or int(row['pair']) != i//4
                                or seen.setdefault(key, signature) != signature
                                or row['passes'] != data[16*(i//4)]['passes']):
                            raise ValueError(f'inconsistent block for {key} {stage}')
                    totals = [sum(int(r['cpu_ns']) for r in block if r['side'] == side)
                              for side in '01']
                    costs.append(math.log(totals[1]/totals[0]))
                pairs = [median(costs[t:t+4]) for t in (0,4,8)]
                logs[key, stage] = median(pairs)
    # Each cell has exactly one API. Equal weighting is valid here because
    # both APIs occur in every fixture and we remove complete fixtures only.
    for line in (ROOT / 'report.txt').read_text().splitlines():
        fields = line.split()
        if len(fields) >= 9 and fields[1] in cells:
            key = fields[1]
            if fields[3:9] != [format_delta(logs[key,k]) for k in STAGES]:
                raise ValueError('report CPU mismatch for ' + key)
            seen.pop(key)
    if seen:
        raise ValueError('missing cells in report')
    return cells, logs


def format_delta(x):
    return f'{math.expm1(x):+.2%}'


if __name__ == '__main__':
    cells, logs = get_ratios()
    exposed = [k for k,(_,g) in cells.items() if not g.startswith('null')]
    print('Checked CPU medians for 36 cells, 6 comparisons, 10368 input rows.')
    print('Post hoc CPU sensitivity, equal fixture weight, no ordinary or control data in averages.')
    print('group cells four_layout_mean omit_r0 omit_r16 omit_r32 omit_r48')
    for group, keys in {
        'all': list(cells),
        'exposed': exposed,
        'natural_exposed': [k for k in exposed if k.startswith('external/')],
        'full_natural': [k for k in exposed if cells[k][0] in ('unseen','shift')],
        'generated_cyrillic': [k for k in exposed if cells[k][1] == 'cyrillic'],
        'null': [k for k in cells if k not in exposed],
    }.items():
        vals = {p:mean(logs[key,p] for key in keys) for p in PHASES}
        print(group, len(keys), *(format_delta(mean(v for p,v in vals.items() if p != drop))
                                 for drop in (None, *PHASES)))
