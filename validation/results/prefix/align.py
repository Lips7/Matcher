from pathlib import Path
import subprocess,sys
p=Path('matcher_rs/src/search/prefix.rs')
s=subprocess.check_output(['git','show','HEAD:'+str(p)],text=True) if len(sys.argv)==1 else p.read_text()
s=s.replace('            // For sparse blocks only visit actual starts, in byte order.','''            // A lead in byte six or seven consumes one or two bytes in the
            // next block. Resume at the scalar boundary to expose whole runs.
            let next = pos + 8 + ((mask >> 55) & 1) as usize + ((mask >> 63) as usize * 2);
            // For sparse blocks only visit actual starts, in byte order.''')
s=s.replace('            pos += 8;','            pos = next;')
p.write_text(s)
