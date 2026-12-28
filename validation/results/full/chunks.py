from pathlib import Path
import random,sys
data=Path(sys.argv[1])
plans=Path(sys.argv[2])
for name,direc in [('fresh',data/'data'), ('confirm',data/'confirm-log/work/data')]:
    cells=[]
    for row in (direc/'external/index.tsv').read_text().splitlines():
        label,family,rows,rules=row.split()
        if family!='literal' or int(rules)>192:continue
        for api in ['is_match','find_any','find','match_ids','find_all']:
            n=min(int(rows),32)
            cells.append(f'external/{label}/batch_{api}@rows,batch:{n}')
    random.Random(410).shuffle(cells)
    for mode in ['rows','batch']:
        (plans/f'{name}-chunks-{mode}.txt').write_text(''.join(s.replace(',batch:',','+mode+':')+'\n' for s in cells))
