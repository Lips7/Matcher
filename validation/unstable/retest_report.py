"""Show all single-query flags for the third plan with their independent repeats."""
from analysis import n, D, median, expm1, csv, defaultdict
for corpus in ['natural','novel']:
 dataset=corpus+'-retest'
 plan={}
 control=n.read(D/f'runs/{dataset}-lean-aa.tsv',plan=plan)
 fresh=n.read(D/f'runs/{dataset}-third.tsv',plan=plan)
 assert set(fresh)==set((D/f'plans/{dataset}.txt').read_text().splitlines())
 noise=n.drift(control)
 print(corpus,'retest drift CPU and wall',*(f'{expm1(v):+.2%}' for v in noise))
 baseline=defaultdict(list)
 for row in csv.DictReader((D/f'runs/{dataset}-third.tsv').open(),delimiter='\t'):
  if row['side']=='0':
   baseline[row['cell']].append(int(row['cpu_ns'])/int(row['passes'])/int(row['units_per_pass']))
 print('case                                            first CPU   wall    new CPU   wall   flag old ns/doc delta ns/doc')
 orig={}
 for path in sorted((D/'runs').glob(corpus+'-*-third.tsv')):
  if not path.name.endswith('-s-third.tsv'):continue
  orig.update(n.read(path))
 for k,val in fresh.items():
  oldcpu,oldwall=map(median,zip(*orig[k]))
  cpu,wall=map(median,zip(*val))
  print(f'{k:48}',*(f'{expm1(v):+8.2%}' for v in [oldcpu,oldwall,cpu,wall]),n.direction(val,noise), f"{median(baseline[k]):10.1f} {median(baseline[k])*expm1(cpu):+10.1f}")
