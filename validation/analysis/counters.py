"""Compare generated full and slim probes. Static instruction sites only."""
import subprocess as sub, re, collections,sys
from pathlib import Path
def command(args):
    return sub.check_output(args,text=True)
def probes(file):
    for line in command(['nm','-S','-C',file]).splitlines():
        if '::search::simd::x86::avx2::<' not in line or '::quads::FoldedPairs' not in line:continue
        fields=line.split(maxsplit=3);start=int(fields[0],16);n=int(fields[1],16)
        name=fields[-1]
        slim='::<true,' in name
        kind=name.split('Quads>::visit<')[-1].split('>::{closure')[0].split('::')[-1]
        asm=command(['objdump','-d','--no-show-raw-insn','--start-address='+str(start),'--stop-address='+str(start+n),file])
        c=collections.Counter(m.group(1) for m in re.finditer(r'^\s*[a-f0-9]+:\s+(\S+)',asm,flags=re.MULTILINE))
        yield (slim,kind,n,sum(c.values()),*(c[k] for k in ['vpshufb','vpaddb','vpand','vperm2i128','vpblendvb','vpmovmskb']))
print('executable slim result code_bytes instructions vpshufb vpaddb vpand vperm2i128 vpblendvb vpmovmskb')
for f in sys.argv[1:]:
    for row in sorted(probes(f)):print(Path(f).name,*row)
