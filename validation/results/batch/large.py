from pathlib import Path
import random
H=Path(__file__).resolve().parents[2]
F=H.parent/'flow'
for name,direc in [('fresh',F/'data'),('confirm',F/'confirm-log/work/data')]:
    cells=[]
    for row in (direc/'external/index.tsv').read_text().splitlines():
        label,family,rows,rules=row.split()
        if family!='literal' or int(rules)<=192:continue
        for api in ['is_match','find_any','find','match_ids','find_all']:
            cells.append(f'external/{label}/batch_{api}@rows,batch:{min(int(rows),32)}')
    random.Random(113).shuffle(cells)
    for mode in ['rows','batch']:
        (H/'plans'/f'{name}-wider-{mode}.txt').write_text(''.join(s.replace(',batch:',','+mode+':')+'\n' for s in cells))
