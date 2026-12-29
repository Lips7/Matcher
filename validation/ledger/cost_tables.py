#!/usr/bin/env python3
"""Summarize direct matcher eval costs with plan and proof provenance."""
from collections import defaultdict, Counter
from pathlib import Path
import csv, re, statistics

ROOT = Path('/workspace/scratch/rethink/mine')
RUNS = ROOT / 'runs'
PLANS = ROOT / 'plans'
OUT = Path('/workspace/scratch/continuum/ledger/cost_tables.txt')
COHORTS = {
    'builtins': ['core-eval', 'core-eval-batch'],
    'nine-language mixed': ['real-eval-mixed'],
    'eight-language Unicode literals': ['real-eval-real', 'real-eval-real-batch'],
    'expression challenge natural-*': ['natural-other', 'natural-other-batch', 'natural-cjk', 'natural-cjk-batch'],
}
FAMILIES = ('literal', 'fold', 'normalize', 'compound', 'mixed-small', 'mixed', 'ascii', 'split', 'dual', 'ordinary', 'rare', 'common', 'mid')

def family(fixture):
    parts = fixture.lower().replace('_', '-').split('-')
    if any(parts[i:i+2] == ['mixed', 'small'] for i in range(len(parts)-1)): return 'mixed-small'
    for p in FAMILIES:
        if p in parts: return p
    for p in parts:
        if p.startswith('head'): return 'natural-head'
        if p.startswith('tail'): return 'natural-tail'
    return 'other'

def length(fixture):
    # Numeric fixture suffixes describe pattern/dictionary sizes or challenge windows;
    # keep those out of the document-length axis and use only explicit length bins.
    for p in ('short', 'medium', 'long'):
        if p in fixture.lower().split('-'): return p
    return 'unspecified'

def parse(run):
    tsv = RUNS / (run + '-direct.tsv')
    plan = PLANS / (run + '.txt')
    if not tsv.is_file() or not plan.is_file(): raise FileNotFoundError(f'{tsv} or {plan}')
    planned = [x.strip() for x in plan.read_text().splitlines() if x.strip()]
    records = defaultdict(list); proofs = defaultdict(set); units = defaultdict(list); side_rows = 0
    with tsv.open(newline='') as fh:
        for row in csv.DictReader(fh, delimiter='\t'):
            if row['side'] != '1': continue
            side_rows += 1
            cell = row['cell']
            # Keep only plan fixtures; the plan is the evidence of intended coverage.
            if cell not in planned: continue
            denom = int(row['passes']) * int(row['units_per_pass'])
            if denom <= 0: continue
            records[cell].append(int(row['cpu_ns']) / denom)
            units[cell].append(int(row['units_per_pass']))
            proofs[cell].add(row['proof'])
    fixtures = []
    for cell in planned:
        if cell not in records: continue
        bits = cell.split('/')
        fixture = bits[-2] if len(bits) > 1 else cell
        op = bits[-1]
        fixtures.append({'run':run, 'cell':cell, 'fixture':fixture, 'op':op,
                         'suite':bits[0] if len(bits)>1 else 'unknown',
                         'length':length(fixture), 'family':family(fixture),
                         'ns':statistics.median(records[cell]), 'n':len(records[cell]),
                         'units':statistics.median(units[cell]),
                         'proofs':','.join(sorted(proofs[cell]))})
    return fixtures, len(planned), side_rows

def fmt(x): return f'{x:,.1f}'
def table(rows, key):
    groups=defaultdict(list); replay=defaultdict(float)
    for r in rows: groups[r[key]].append(r['ns']); replay[r[key]] += r['ns']*r['units']
    return sorted(((k,statistics.mean(v),replay[k],len(v)) for k,v in groups.items()), key=lambda x:(-x[2],x[0]))

all_lines=[]
for cohort, runs in COHORTS.items():
    data=[]; provenance=[]
    for run in runs:
        rows, plan_n, side_n = parse(run); data.extend(rows)
        provenance.append((run, plan_n, side_n, len(rows), len({p for r in rows for p in r['proofs'].split(',') if p})))
    all_lines.append(f'## {cohort}')
    all_lines.append('sources: ' + ', '.join(runs))
    all_lines.append('run | plan rows | side=1 TSV rows | covered cells | distinct proof ids')
    for p in provenance: all_lines.append(' | '.join(map(str,p)))
    proof_cells=defaultdict(int)
    for r in data:
        for proof in r['proofs'].split(','):
            if proof: proof_cells[proof] += 1
    all_lines.append(f'proof-id coverage: {len(proof_cells)} unique proof ids across {sum(proof_cells.values())} cells; ids are retained on the top-cell evidence rows below')
    stress=[]
    if cohort == 'builtins':
        stress=[r for r in data if r['cell'].startswith('mixed-rules/8192-t25-dense/')]
        data=[r for r in data if r not in stress]
        all_lines.append(f'isolated synthetic density stress: {len(stress)} cells; equal-call mean={fmt(statistics.mean(r["ns"] for r in stress))} ns/unit; replay total={fmt(sum(r["ns"]*r["units"] for r in stress)/1e6)} ms')
        for r in sorted(stress,key=lambda x:x['cell']): all_lines.append(f'  {r["cell"]} | {r["ns"]:.1f} ns/unit | units_per_pass={r["units"]:g} | proof={r["proofs"]}')
    all_lines.append(f'covered fixture-operation cells={len(data)}; equal-call mean={fmt(statistics.mean(r["ns"] for r in data))} ns/call; all-rows replay total={fmt(sum(r["ns"]*r["units"] for r in data)/1e6)} ms')
    for key in ('suite','length','op','family'):
        all_lines.append(f'by {key}: key | equal-call ns/call | replay ms | calls')
        for k,mean,total,n in table(data,key): all_lines.append(f'  {k} | {fmt(mean)} | {total/1e6:.3f} | {n}')
    all_lines.append('largest individual cells (median ns/unit; proof ids retained):')
    for r in sorted(data,key=lambda x:(-x['ns'],x['cell']))[:8]: all_lines.append(f'  {r["ns"]:.1f} | {r["cell"]} | n={r["n"]} | proof={r["proofs"]}')
    all_lines.append('')
all_lines += [
'Interpretation / test panels:',
"- Equal-call weighting averages one per-unit call for each covered fixture-operation cell. All-rows replay multiplies each cell per-unit median by units_per_pass and sums across cells, as if every planned unit is processed once. Batch and scalar APIs count as separate calls.",
'- Exact panels: natural-other `external/ru-long-head2048` vs `external/ru-long-tail2048`, same `find`/`match_ids_into`/`batch_find` operations; eight-language literals `external/el-common-long` vs `external/he-common-long` for `find_all_into` and `match_ids_into`; nine-language mixed `external/rucommon-mixed-long` vs `external/jacommon-mixed-long` for `find_all_into` and `match_ids_into`; builtins `varied/ascii-fold-2048` vs `varied/ascii-literal-2048` for `find` and `find_all_into`. Keep pairs in matching API, size and length.',
'- Broad candidates are the highest replay-ms buckets in the four tables; use top individual cells to select concrete fixtures for profiles.',
'- Confounders: CPU ns is amortized by passes × units_per_pass and then medianed across side=1 rows; fixture repetitions are not independent. Batch API cells have different amortization and semantics. Language and family labels come from fixture names, not measured code paths. Numeric fixture tokens can describe dictionary sizes or challenge windows, so length tables use only explicit short/medium/long labels. Proof ids differ by row and are retained as a coverage trace.',
'- `side=1` is the measured candidate side. Excluded every `*-check-*` and `*-repeat-*` file by selecting the listed primary direct runs only. Plans and TSVs are read-only inputs.'
]
OUT.write_text('\n'.join(all_lines)+'\n')
print(OUT)
