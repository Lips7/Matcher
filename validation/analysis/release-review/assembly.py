"""Static x86-64 ELF check, no benchmark execution. nm/objdump; address-dependent fields are masked below."""
from pathlib import Path
import subprocess, csv, sys, hashlib, re
here=Path(__file__).resolve().parent
lab=Path(sys.argv[1]) if len(sys.argv)>1 else Path('/workspace/scratch/batchlab')
def digest(b):return hashlib.sha256(b).hexdigest()
def capture(*args):return subprocess.check_output(args,text=True).splitlines()
def fields(name):
    if 'Rows>::walk::<' in name:
        if 'scan_normalized' in name:return 'rows.normalized.'+('retire' if 'scan_normalized<true>' in name else 'regular')
        if 'scan_folded<true, false>::{closure#1}' in name:return 'rows.projected.retire'
    if name.startswith('<matcher_rs::compiler::Compiled>::scan_normalized'):
        return 'scan.normalized.'+('retire' if '::<true>' in name else 'regular')
    if name.startswith('<matcher_rs::search::xor::Normalized>::scan::') and 'scan_normalized' in name:
        return 'callback.normalized.'+('retire' if 'scan_normalized<true>' in name else 'regular')
def inspect(path,base,size,kind):
    lines=capture('objdump','-dw','-Mintel','--start-address='+hex(base),'--stop-address='+hex(base+size),path)
    raw,masked,offsets=bytearray(),bytearray(),[]
    for line in lines:
        if not re.match(r'^\s*[0-9a-f]+:\t',line):continue
        addr,b,op=line.strip().split('\t',2)
        s=int(addr[:-1],16)
        assert s==base+len(raw)
        code=bytes.fromhex(b)
        raw+=code
        # Ignore direct near transfers to a different function and RIP-relative address fields.
        # All other opcode bytes, branch displacements within the function and immediates remain.
        direct=re.match(r'^(?:call|jmp)\s+([0-9a-f]+)\s+<',op)
        if direct and not base<=int(direct.group(1),16)<base+size:
            assert len(code)==5 and code[0] in (0xe8,0xe9), op
            offsets.append(hex(s-base))
            code=code[:-4]+bytes(4)
        elif '[rip' in op:
            m=re.search(r'\[rip\+0x([0-9a-f]+)\]',op)
            assert m,op
            disp=(int(m.group(1),16)&0xffffffff).to_bytes(4,'little')
            assert code.count(disp)==1,op
            offsets.append(hex(s-base))
            code=code.replace(disp,bytes(4))
        masked+=code
    assert len(raw)==size
    region=raw[0x70:0x14c] if kind.startswith('rows.normalized') else b''
    if region:
        assert len(region)==220 and region==masked[0x70:0x14c]
    return digest(raw),digest(masked),digest(region) if region else '',','.join(offsets)
with (here/'assembly.tsv').open('w') as f:
    w=csv.writer(f,delimiter='\t',lineterminator='\n')
    w.writerow(['worker','sha256','function','vma','mod64','bytes','raw_sha256','masked_sha256','first_loop_region_sha256','masked_instruction_offsets'])
    for name in ['views11','source12','full13','solid16','switch17','segments12','extended12','weave13']:
        p=lab/('profile-on-'+name)
        h=digest(p.read_bytes())
        for r in capture('nm','-SC',p):
            tokens=r.split(maxsplit=3)
            if len(tokens)!=4:continue
            addr,n,t,sym=tokens
            kind=fields(sym)
            if kind:
                address,size=int(addr,16),int(n,16)
                info=inspect(p,address,size,kind)
                w.writerow([name,h,kind,hex(address),address%64,size,*info])
                print(name,kind,hex(address),address%64,size,info[1][:12],info[2][:12],flush=True)
