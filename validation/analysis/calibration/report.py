"""Read verified panels. Summaries are paired CPU or elapsed cost, candidate / baseline."""
import argparse
import csv
import math
import statistics as st
from pathlib import Path

from run import DATA, KINDS, RESIDUES, ROOT, panel, read
import native_report as nr

LAYOUTS = KINDS[1:]
ALL = ('aa', *KINDS)


def get_data(folder):
    if not (folder / 'complete').exists():
        raise ValueError('measurement not finished')
    if (folder / 'panel.tsv').read_bytes() != (ROOT / 'panel.tsv').read_bytes():
        raise ValueError('panel was changed')
    panels, labels = panel(folder / 'panel.tsv')
    layouts = {}
    for build in ('proof8','offset8'):
        rows = list(csv.DictReader((folder / f'{build}.tsv').read_text().splitlines(), delimiter='\t'))
        forms = {int(r['mod64']): r['file'] for r in rows}
        if len(rows) != 4 or set(forms) != set(RESIDUES) or set(forms.values()) != {
            f'profile-{p}' for p in RESIDUES
        }:
            raise ValueError('invalid manifest')
        for row in rows:
            if int(row['address'],16) % 64 != int(row['mod64']):
                raise ValueError('incorrect residue')
        layouts[build] = forms
        print(build, 'size', rows[0]['size'], 'VMA', ', '.join(
            f"{r['file']}={r['address']}" for r in rows))
    plan = list(csv.DictReader((folder / 'plan.tsv').read_text().splitlines(), delimiter='\t'))
    if len(plan) != 20:
        raise ValueError('wrong plan length')
    expect = {(p,k) for p in DATA for k in KINDS}
    for r in plan:
        pair = (r['panel'],r['comparison'])
        expect.remove(pair)
        for b,forms in layouts.items():
            name = 'profile-0' if pair[1]=='ordinary' else forms[int(pair[1][1:])]
            if r[b] != name:
                raise ValueError(f'wrong pairing at {pair}')
    samples = {k:{} for k in ALL}
    clocks = {k:{} for k in ALL}
    base = {}
    for p, expected in panels.items():
        schedule = {}
        for k in ALL:
            sub = read(folder / f'{p}-{k}.tsv', expected, schedule, clocks=clocks[k],
                       baselines=base if k == 'aa' else None)
            samples[k].update(sub)
    return labels, samples, clocks, base


def score(v):
    return f'{math.expm1(v):+.2%}'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('folder', nargs='?', type=Path, default=ROOT/'runs')
    args = parser.parse_args()
    labels, samples, clocks, base = get_data(args.folder)
    noise = nr.drift(samples['aa'])
    print('36 cells, 5 fresh A/B sweeps, checked against the original A/A CPU, proof, units and schedule.')
    print('A/A p90 absolute log drift expressed as cost',*(score(x) for x in noise))
    print('comparison   p50,p90 wall/CPU for A   p50,p90 for B   p90 paired disagreement')
    for key in ALL:
        print(f'{key:<12}', *(f'{v:.3f}' for v in nr.clock_summary(clocks[key])))
    groups = {'all': list(labels), 'exposed': [k for k,g in labels.items() if not g.startswith('null')],
              'null':[k for k,g in labels.items() if g.startswith('null')]}
    for g in sorted(set(labels.values())):
        groups[g] = [k for k,v in labels.items() if v==g]
    groups['two-heavy'] = [k for k,g in labels.items()
                           if g in ('ar-he','cyrillic') or k.startswith(('external/bg-', 'external/uk-'))]
    groups['three-heavy'] = [k for k in labels if k.startswith(('external/ka-', 'external/ta-'))]
    for api in ('find','is_match'):
        groups['exposed-'+api] = [k for k in groups['exposed'] if k.endswith('/'+api)]
    for ix,clock in enumerate(('CPU','wall')):
        print(f'{clock} cost. Mean and range only across r0, r16, r32, r48. Each fixture has equal log weight.')
        print('group cells AA ordinary r0 r16 r32 r48 log_mean min max cells_lower_all4 cells_higher_all4')
        for g,keys in groups.items():
            logs = {}
            for kind in ALL:
                subset = {k:samples[kind][k] for k in keys}
                logs[kind] = math.log1p(nr.summarize(subset,noise)[2+ix])
            phases = [logs[k] for k in LAYOUTS]
            vals = [[st.median(row[ix] for row in samples[kind][key]) for kind in LAYOUTS]
                    for key in keys]
            print(f'{g:<18}', len(keys),*(score(v) for v in logs.values()),score(st.mean(phases)),
                  score(min(phases)),score(max(phases)),sum(max(x)<0 for x in vals),sum(min(x)>0 for x in vals))
    print('Each comparison by fixed A/A unit CPU weighting and number of cells beyond dual-clock A/A drift')
    print('group comparison unit_CPU unit_wall down up')
    for g in ('all','exposed','null','two-heavy','three-heavy'):
        for key in KINDS:
            subset = {k:samples[key][k] for k in groups[g]}
            u,v,*_ = nr.cost_mix(subset, base, replay=False)
            print(g,key,f'{u:+.2%}',f'{v:+.2%}',*nr.summarize(subset,noise)[4:])
    print('group cell ref_CPU_ns_per_doc [AA ordinary r0 r16 r32 r48 log_mean min max] x [CPU wall] [dual_clock_dir] x 6')
    for name,group in labels.items():
        row = []
        for ix in (0,1):
            vals = [st.median(point[ix] for point in samples[lab][name]) for lab in ALL]
            row.extend(score(x) for x in [*vals,st.mean(vals[2:]),min(vals[2:]),max(vals[2:])])
        units, costs = base[name]
        print(group,name,f'{costs[0]/units:.2f}',*row,*(nr.direction(samples[k][name],noise) for k in ALL))


if __name__ == '__main__':
    main()
