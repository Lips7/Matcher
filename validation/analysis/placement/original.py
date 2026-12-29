"""Compare instructions and mark changed relocation positions in both original executables."""
import sys
from pathlib import Path
import native_layout as nl
import hashlib,subprocess
root=Path(__file__).resolve().parent
sym=(root/'symbol').read_text().strip()
coded=[]
for name in ['joint9','ends10']:
    path=Path(sys.argv[1])/('profile-on-'+name)
    addr,body,symbol=nl.symbol_info(path,sym)
    coded.append(body)
    print(name,hex(addr),addr%64,len(body),hashlib.sha256(body).hexdigest())
    args=['objdump','-d','--no-show-raw-insn','-M','intel','--start-address='+hex(addr),'--stop-address='+hex(addr+len(body)),str(path)]
    asm=subprocess.check_output(args,text=True)
    (root/(name+'.asm')).write_text(asm)
assert len(coded[0])==len(coded[1])
print('different byte positions',*[hex(i) for i,(a,b) in enumerate(zip(*coded)) if a!=b])
