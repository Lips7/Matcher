from pathlib import Path
import csv,sys
v=Path(__file__).parent
for stem in sys.argv[1:]:
 with (v/(stem+'.tsv')).open() as f:
  rows=list(csv.DictReader(f,delimiter='\t'))
 assert rows and all(r['cpu']=='2' for r in rows)
 cells={r['cell'] for r in rows}
 n=len(rows)//len(cells)
 assert len(rows)==n*len(cells) and n%4==0
 for c in cells:
  selected=[r for r in rows if r['cell']==c]
  assert len(selected)==n and len({(r['proof'],r['units_per_pass']) for r in selected})==1
  for i in range(0,n,4):
   block=selected[i:i+4]
   assert ''.join(r['side'] for r in block) in ('0110','1001')
   assert len({(r['pair'],r['block'],r['passes']) for r in block})==1
 print(stem,len(cells),'x',n//4, 'blocks')
