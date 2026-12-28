import sys, math
from pathlib import Path
from statistics import median,fmean
from collections import defaultdict
sys.path.insert(0,"scripts/perf")
import native_report as n
root=Path(__file__).resolve().parent
for table in sys.argv[1:]:
 print(table)
 data=n.read(root/(table+".tsv"))
 groups=defaultdict(list)
 for name,pairs in data.items():
  suite,case,api=name.split('/')
  label=suite.replace('-holdout','').replace('-dev','')
  if suite.startswith("varied"):label='-'.join(case.split('-')[:2])
  if suite.startswith("corpus"):label=case
  row=median(v[0] for v in pairs)
  groups[label].append(row);groups['all'].append(row)
 for label,rows in groups.items():
  print(f'{label:>25} {len(rows):3} {math.expm1(fmean(rows)):+6.1%} range {math.expm1(min(rows)):+6.1%} {math.expm1(max(rows)):+6.1%}')
