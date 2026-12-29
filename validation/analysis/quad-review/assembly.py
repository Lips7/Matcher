"""Inspect only the recorded x86-64 ELF builds. No worker execution."""
import argparse
from hashlib import sha256
from pathlib import Path
import re
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('workers', nargs='?', type=Path, default=Path('/workspace/scratch/batchlab'))
args = parser.parse_args()
names = ['ax-isolated', 'on-stack6', 'on-proof8']
rows = {
    'vbmi': [(0x433a40,0x9e8),(0x45a0c0,0x9e8),(0x5666a0,0x9e8)],
    'cb': [(0x452840,0x7dc),(0x48a640,0x7ad),(0x596f10,0x7ad)],
    'class': [(0x4c1b50,0x252),(0x505d10,0x252),(0x6123a0,0x13e)],
    'quads': [(0x41ac80,0x1618),(0x3c8430,0x16bd),(0x4d83e0,0x16bd)],
    'fold': [(0x37e0a0,0x21a3),(0x3866d0,0x3d4b),(0x496680,0x3d4b)],
}


def output(*command):
    return subprocess.check_output(command, text=True)


sections = {name: [] for name in rows}
for i,name in enumerate(names):
    binary = args.workers / ('profile-' + name)
    print(name, sha256(binary.read_bytes()).hexdigest())
    syms = output('nm', '-CS', '--defined-only', binary)
    header = output('objdump','-h','-j','.text',binary)
    info = next(k.split() for k in header.splitlines() if ' .text ' in k)
    for key, locations in rows.items():
        addr,length = locations[i]
        line = next(k for k in syms.splitlines() if k.startswith(f'{addr:016x} {length:016x} t '))
        offset = addr-int(info[3],16)+int(info[5],16)
        with binary.open('rb') as f:
            f.seek(offset)
            raw = f.read(length)
        dis = output('objdump','-d','-M','intel','--no-show-raw-insn',
                     f'--start-address={addr}',f'--stop-address={addr+length}',binary)
        ins = [(int(m[1],16)-addr,m[2]) for m in re.finditer(r'^\s*([0-9a-f]+):\s+(\S+)',dis,re.M)]
        print(key,hex(addr),length,len(ins),'residue',addr%64,line.split(maxsplit=3)[-1])
        sections[key].append((raw,ins))
for key, records in sections.items():
    for i in (0,1):
        a,b = records[i],records[-1]
        if len(a[0]) == len(b[0]):
            diff = sum(x!=y for x,y in zip(a[0],b[0]))
            print(key,names[i],'vs proof8, same relative mnemonic locations',a[1]==b[1],
                  'differing bytes',diff)
for start,end in ((0x316,0x420),(0x6f0,0x72e)):
    bodies = {raw[start:end] for raw,_ in sections['vbmi']}
    if len(bodies) != 1:
        raise ValueError('window changed')
    print('VBMI window',hex(start),hex(end),sha256(bodies.pop()).hexdigest())
