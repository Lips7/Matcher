"""Summarize sign extension in the actual six-lane and batch functions."""
from collections import Counter
from pathlib import Path
from subprocess import check_output
import re,sys
dest=Path(__file__).resolve().parent
for exe in map(Path,sys.argv[1:]):
 name=exe.name.removeprefix('profile-on-')
 source=check_output(['nm','-CS','--defined-only',exe],text=True)
 entries=[]
 for row in source.splitlines():
    if not any(k in row for k in ('::PlainBlocks>::scan_block','::BatchDfa>::exists','::scan_lanes::<6, false','::Table<false>>::probe','::BatchDfa>::evidence')):continue
    addr,size,t,sym=row.split(maxsplit=3)
    if t.lower()!='t':continue
    entries.append((int(addr,16),int(size,16),sym))
 assert entries
 for addr,size,sym in entries:
    data=check_output(['objdump','-d','--no-show-raw-insn','-M','intel','--start-address='+hex(addr),'--stop-address='+hex(addr+size),exe],text=True)
    data=re.sub('<[^\n]+>','',data)
    f=dest/f'{name}-{addr:x}.asm'
    f.write_text(data)
    ops=Counter()
    for op in data.splitlines():
        if 'movsxd' in op: ops['load_sx' if '[' in op else 'reg_sx']+=1
        for m in ('or','cmp','set','test'):
            if re.search(r'\s'+m+r'\w*\s',op):ops[m]+=1
    print(name,f.name,size,dict(ops),sym[:96])
