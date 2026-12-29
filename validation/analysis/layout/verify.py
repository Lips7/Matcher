#!/usr/bin/env python3
"""Check layout and byte-for-byte identity of a named hot path in linked x86-64 ELFs."""
import argparse, re, subprocess
from pathlib import Path
def command(*args):
    return subprocess.check_output(args,text=True)
def hot(file,symbol):
    syms=[line for line in command('nm','-CS',file).splitlines() if symbol in line]
    if len(syms)!=1:
        raise SystemExit(f'{file} expected one match for {symbol!r}, found {len(syms)}')
    start,n=(int(v,16) for v in syms[0].split()[:2])
    section=next(line.split() for line in command('objdump','-h',file).splitlines() if ' .text ' in line)
    length,vma,_,offset=(int(v,16) for v in section[2:6])
    assert vma<=start<start+n<=vma+length
    with file.open('rb') as f:
        f.seek(start-vma+offset)
        body=f.read(n)
    # In the target Rows::walk instantiation the ordinary path has one return.
    # Only bounds panic stubs with PC-relative external addresses follow it.
    asm=command('objdump','-d','--no-show-raw-insn',f'--start-address={start}',f'--stop-address={start+n}',file)
    ret=re.search(r'^\s*([0-9a-f]+):\s+ret\s*$',asm,re.M)
    if not ret:
        raise SystemExit(f'{file} missing ret')
    size=int(ret[1],16)-start+1
    assert body[size-1]==0xc3
    return start,n,body[:size]
def check(folder,needle,compare):
    print('binary address mod64 bytes hot_bytes_through_RET same_hot_bytes delta')
    first,span,ref=hot(folder/'profile-0',needle)
    for pad in (0,16,32,48):
        file=folder/f'profile-{pad}'
        start,n,chunk=hot(file,needle)
        print(file.name,hex(start),start%64,n,len(chunk),chunk==ref,start-first)
        if (start-first,n,chunk)!=(pad,span,ref):
            raise SystemExit('Unexpected layout, function size or hot code. Inspect before using measurements.')
    for file in compare:
        start,n,chunk=hot(file,needle)
        print(file.name,hex(start),start%64,n,len(chunk),chunk==ref,start-first)
        if chunk!=ref:
            raise SystemExit('Reference hot code differs')
if __name__=='__main__':
    p=argparse.ArgumentParser()
    p.add_argument('folder',type=Path)
    p.add_argument('--symbol',default=' <matcher_rs::search::xor::Rows>::walk::<true, false, (&matcher_rs::search::xor::Report, usize),')
    p.add_argument('--compare',type=Path,action='append',default=[])
    a=p.parse_args()
    check(a.folder,a.symbol,a.compare)
