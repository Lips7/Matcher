from pathlib import Path
import random,csv
D=Path(__file__).resolve().parent
H=D.parent
rng=random.Random(317)
def plan(name):
 return (H/'plans'/(name+'.txt')).read_text().splitlines()
def emit(p,cells):
 assert len(set(cells))==len(cells)
 rng.shuffle(cells)
 (D/(p+'.txt')).write_text('\n'.join(cells)+'\n')
 print(p,len(cells))
target=set()
for r in csv.DictReader(open(H/'results/explain/key-ids.tsv'),delimiter='\t'):
 if int(r['compiler.Group> as core'])>0:
  target.add('/'.join(r[k] for k in ('suite','case','query')))
# Compare all previous high flags first, then all other built-in
# queries with observed group dispatch across the four main results.
flags=plan('batch-replicate')+plan('singles-replicate')
emit('flags',flags)
for p in ['singles','batch']:
 emit(p,[cell for cell in plan(p) if cell in target and cell not in flags and cell.split('/')[-1] not in ('match_ids','find_any','find_all')])
# Exercise every family and length per language with rotating single APIs.
# Also include one batch per family/length distributed across each language triple.
api=['is_match','find','match_ids_into','find_all_into']
for p,regions in [('fresh','de en es'),('confirm','fr it nl'),('hold','pt ro sv')]:
 cells=[]
 available=set(plan('hold-single')+plan('hold-batch') if p=='hold' else plan(p))
 for i,fam in enumerate(('norm','logic','mixed','mixed-small','frequent','large')):
  for j,size in enumerate(('short','medium','long')):
   for l,lang in enumerate(regions.split()):
    name='external/'+lang+'-'+size+'-'+fam+'/'
    call=api[(i+j+l)%4]
    cells.append(name+call)
    if l==(i+j)%3:
      cells.append(name+('batch_is_match','batch_match_ids','batch_find','batch_find_all')[(i+2*j)%4])
 assert set(cells)<=available, set(cells)-available
 emit(p,cells)
emit('rules',[r for r in plan('rules-ordinary') if r.endswith('/is_match')])
