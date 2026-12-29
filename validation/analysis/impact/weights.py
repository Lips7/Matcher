from impact import *
from statistics import median
bins=defaultdict(list)
for subdir,panels in [('probe','natural-other natural-cjk novel-s novel-hold-s language-s rules-eval'),('exposure','confirm-eval hold-eval fresh-eval')]:
 for panel in panels.split():
  path=Path('../../eleventh',subdir,'runs',panel+'-views11.tsv')
  for row in csv.DictReader(path.open(),delimiter='\t'):
   if row['side']!='1': continue
   kind,name,api=row['cell'].split('/')
   if api not in ('find_all_into','match_ids_into'):continue
   bins[(panel,name,api)].append(int(row['cpu_ns'])/(int(row['passes'])*int(row['units_per_pass'])))
cost={k:median(v) for k,v in bins.items()}
for panel in ['all','natural','natural-cjk']:
 for lang in ['all','ja','zh','ko']:
  chosen={k:u for k,u in cost.items() if panel=='all' or k[0].startswith(panel)}
  active={k:u for k,u in chosen.items() if k[0]=='natural-cjk' and '-short-' not in k[1] and (lang=='all' or k[1].startswith(lang+'-')) and A[k[1].replace('-long-','-medium-')]['index'].startswith('prefix')}
  print(panel,lang,len(active),len(chosen),round(100*sum(active.values())/sum(chosen.values()),2))
