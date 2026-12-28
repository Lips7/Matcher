from pathlib import Path
import subprocess
p=Path('matcher_rs/src/search/prefix.rs')
s=subprocess.check_output(['git','show','HEAD:'+str(p)],text=True)
s=s.replace('let mut mask = triple_starts(&bytes[pos..]);','let word = u64::from_le_bytes(bytes[pos..pos+8].try_into().unwrap());')
s=s.replace('if mask == 0x0080_0000_8000_0080 {','if word & 0x00f0_0000_f000_00f0 == 0x00e0_0000_e000_00e0 {')
s=s.replace('            while mask != 0 {','            let mut mask = triple_starts(&bytes[pos..]);\n            while mask != 0 {')
p.write_text(s)
