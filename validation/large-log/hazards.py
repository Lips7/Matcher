from pathlib import Path
import sys
root=Path(__file__).resolve().parent
sys.path.insert(0,str(root.parent/'large-tree'/'scripts'/'perf'))
import native_report as n
for plan in ['density','scripts-large-ids']:
 base=root if plan=='density' else root.parent/'runs'
 layout={}
 aa,bb=(n.read(base/f'{plan}-{k}.tsv',plan=layout) for k in ['aa','lane3'])
 rows=[cell for cell,pairs in bb.items() if n.direction(pairs,n.drift(aa))>0]
 if plan=='density':
  rows+=['external/miss-8-2048/find_all_into','external/all-8-3800/find_all_into','external/none-4096-2048/find_all_into','external/none-4096-3800/find_all_into','external/none-256-2048/find_all_into']
  out=root/'hazards.txt'
 else:out=root.parent/'plans/scripts-large-repeat.txt'
 out.write_text('\n'.join(dict.fromkeys(rows))+'\n')
 print(out,rows)
