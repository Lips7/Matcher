import subprocess as sub
import re, sys
for file in sys.argv[1:]:
    print(file)
    lines=sub.check_output(['nm','-SC',file],text=True).splitlines()
    for line in lines:
        if 'ordered' not in line: continue
        if 'Stop<(u32, usize)>' not in line and not ('Stop<' not in line and 'first::Hit>' in line) and not 'Stop<matcher_rs::search::first::Hit>' in line: continue
        addr,size=[int(x,16) for x in line.split()[:2]]
        if size < 0x100: continue
        print(line[:160])
        text=sub.check_output(['objdump','-d','--no-show-raw-insn',f'--start-address={addr}',f'--stop-address={addr+size}',file],text=True)
        code=text.splitlines()
        for n,row in enumerate(code):
            if 'movzwl' not in row: continue
            if len([1 for r in code[n:n+31] if 'movzwl' in r]) < 4: continue
            for r in code[n-6:n+30]: print(r.split('<')[0])
            break
