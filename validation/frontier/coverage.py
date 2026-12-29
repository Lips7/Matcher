"""Summarize standalone differential diagnostics. Timing workers carry no counters."""
from collections import Counter, defaultdict
from pathlib import Path
import sys
root=Path(__file__).resolve().parent
for variant in (sys.argv[1:] or ['defer','compact']):
    groups=defaultdict(Counter)
    memory=[]
    data=(root/'results'/f'{variant}-activation.log').read_text()
    assert 'test result: ok.' in data
    for line in data.splitlines():
        _,sep,rest=line.partition('ACT\t')
        if sep:
            family,case,*values=rest.split('\t')
            counts=dict(zip('n matched active settled bytes covered'.split(),map(int,values),strict=True))
            for label in ['ALL',family]:
                groups[label].update(counts)
            if family.startswith('natural-'):
                groups[family+' '+case.split('-')[2][:4]].update(counts)
        _,sep,rest=line.partition('MEM\t')
        if sep:
            family,case,slots,width,words,size=rest.split('\t')
            memory.append((int(size)+int(slots)*int(width)+int(words),case,int(slots),int(width),int(words)))
    print(variant, 'docs matched active settled bytes covered')
    for family,counts in sorted(groups.items()):
        print(f'{family:20} {counts["n"]:4} {counts["matched"]:4} {counts["active"]:4} {counts["settled"]:4} {counts["bytes"]:9} {counts["covered"]:9}')
    if memory:
        print('Retained table, pool and metadata, excluding the option field and allocator overhead')
        print('bytes case slots slot_width word_bytes')
        for row in sorted(memory,reverse=True):
            print(*row)
