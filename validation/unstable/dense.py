"""Indirect comparison of lead vs rows experiments for the same cases. Pass the parent project's runs directory as the only argument."""
from analysis import D, n, csv, defaultdict, median, mean, expm1, Path, sys
runs=Path(sys.argv[1])
for panel, subset in [('natural-other','natural-s'),('natural-cjk','natural-ko-s')]:
 keys=set((D/f'plans/{subset}.txt').read_text().splitlines())
 plan={};aa=n.read(runs/f'{panel}-aa.tsv',plan=plan)
 groups=defaultdict(list)
 variants=['lead','rows','lean','merge']
 all_rows=[n.read(runs/f'{panel}-{v}.tsv',plan=plan) for v in variants]
 baselines=defaultdict(list)
 for r in csv.DictReader((runs/f'{panel}-aa.tsv').open(),delimiter='\t'):
  baselines[r['cell']].append(int(r['cpu_ns'])/int(r['passes'])/int(r['units_per_pass']))
 for k in sorted(keys):
  base=median(baselines[k])
  cpus=[median(c for c,w in rows[k]) for rows in all_rows]
  _,case,api=k.split('/')
  for j in ['all',api,case.split('-')[2],('bool' if api=='is_match' else 'full')]:
   groups[j].append((base,cpus))
 print(panel,subset,'same program baseline e5f9782. Ratios across independently paired runs.')
 print('            cells   lead/base rows/base lean/base merge/base rows/lead (CPU geomean, cost weighted)')
 for k,rows in sorted(groups.items()):
  ratios=list(zip(*(c for a,c in rows)))
  diff=[b-a for a,b in zip(*ratios[:2])]
  costs=[sum(n*(1+expm1(t)) for (n,_),t in zip(rows,ratios[i])) for i in range(2)]
  print(f'{k:15} {len(rows):3}',*(f'{expm1(mean(group)):+9.2%}' for group in [*ratios,diff]),f'{costs[1]/costs[0]-1:+9.2%}')
