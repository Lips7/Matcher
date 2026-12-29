"""Dense rows before and across the normal per-document saturation threshold."""
from pathlib import Path
import random, sys
root=Path(sys.argv[1])/'external'
root.mkdir(parents=True)
cells=[]
index=[]
for count in [1,3,8,24,32]:
    for width in [56,96]:
        key=f'compact-{count}-len{width}'
        docs=[('a '*count).strip().ljust(width)]*32
        if len(docs[0])>width: continue
        rules=[f'a|d{i:03}&e{i:03}' if i%2 else f'a|b{i:03}&c{i:03}' for i in range(128)]
        index.append(f'{key}\texpression\t{len(docs)}\t{len(rules)}')
        for ext,values in [('docs',docs),('rules',rules)]:
            (root/f'{key}.{ext}').write_text('\n'.join(values)+'\n')
        cells += [f'external/{key}/{name}' for name in ['batch_find','batch_find_all','batch_match_ids']]
(root/'index.tsv').write_text('\n'.join(index)+'\n')
random.Random(531).shuffle(cells)
(root.parent/'compact.txt').write_text('\n'.join(cells)+'\n')
