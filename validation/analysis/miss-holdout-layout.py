"""Optional inspection of the first-report loop in the Linux x86-64 paired binaries."""
from argparse import ArgumentParser
from pathlib import Path
import subprocess
parser = ArgumentParser(description=__doc__)
parser.add_argument("directory",type=Path)
args=parser.parse_args()
reference=None
for name in ('miss','guard6','union6','stack6','bounded'):
    binary=args.directory/('profile-on-'+name)
    symbols=subprocess.check_output(['nm','-S',binary],text=True).splitlines()
    row,=[r for r in symbols if '4Rows4walk' in r and '6ReportjEN' in r and '5first' in r]
    addr,size = (int(x,16) for x in row.split()[:2])
    text=subprocess.check_output(['objdump','-d','--insn-width=16','--start-address='+hex(addr),
                                  '--stop-address='+hex(addr+size),binary],text=True)
    code=b''
    for line in text.splitlines():
        cols=line.split('\t')
        if len(cols)<3:continue
        code+=bytes.fromhex(cols[1])
        if cols[2].strip().startswith('ret'):break
    if reference is None:reference=code
    print(name,hex(addr),size,addr%64,len(code),code==reference)
