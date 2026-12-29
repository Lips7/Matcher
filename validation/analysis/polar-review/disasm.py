"""Render static instruction snippets of saved binaries, without executing them."""
import hashlib
from pathlib import Path
import subprocess
import sys

symbols = {
    'six': '::scan_lanes::<6, false, (), <matcher_rs::search::lanes::PlainBlocks>::scan_block',
    'rows': '::scan::<false, 0, <matcher_rs::search::batch::BatchDfa>::exists',
    'first': '::scan_contiguous::<(u32, usize), <matcher_rs::search::dense::Table<false>>::earliest',
}
for worker in sys.argv[1:] or ['batchongo-base', 'batchongo-signed', 'on-views11']:
    path = Path('/workspace/scratch/batchlab') / ('profile-' + worker)
    names = subprocess.check_output(['nm', '--defined-only', '-C', '-S', path], text=True)
    print(worker, hashlib.sha256(path.read_bytes()).hexdigest())
    for tag, fragment in symbols.items():
        choices = [line for line in names.splitlines() if fragment in line]
        if len(choices) != 1:
            print(worker, tag, 'ambiguous or missing', len(choices))
            continue
        addr, size, _, name = choices[0].split(maxsplit=3)
        start, count = int(addr,16), int(size,16)
        lines = subprocess.check_output(['objdump', '-d', '--no-show-raw-insn',
                   '--start-address='+str(start), '--stop-address='+str(start+count), path],
                   text=True).splitlines()
        ops = [line.strip().split(' <')[0] for line in lines if ':\t' in line]
        n = 6 if tag == 'six' else 4
        # Find first cluster of n byte-class (u16) loads.
        hits = [i for i,line in enumerate(ops) if 'movzwl' in line and (',2)' in line or tag=='first')]
        print(tag, hex(start), hex(count), len(hits))
        for i in range(len(hits)-n+1):
            if hits[i+n-1] - hits[i] < n * 14:
                print(*ops[max(0,hits[i]-5):hits[i+n-1]+24], sep='\n')
                break
