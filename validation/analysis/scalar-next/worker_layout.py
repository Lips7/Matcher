"""Compare the static symbol maps of archived workers, no execution."""
import argparse,subprocess
from collections import Counter
from pathlib import Path
base=Path('/workspace/scratch/batchlab')
args=argparse.ArgumentParser(description=__doc__)
args.add_argument('--extra',nargs='*',default=[],help='additional profile-on-* suffixes')
options=args.parse_args()
def symbols(name):
    worker=base/('profile-on-'+name)
    rows={}; helpers={}
    for line in subprocess.check_output(['nm','-CS','--size-sort',str(worker)],text=True).splitlines():
        if '::xor::Rows>::' not in line:continue
        addr,size,_,symbol=line.split(maxsplit=3)
        if '::xor::Rows>::walk::<' in symbol:rows[symbol]=(int(addr,16),int(size,16))
        elif '::xor::Rows>::build' not in symbol:helpers[symbol]=(int(addr,16),int(size,16))
    if helpers:
        print(name,'additional Rows helpers, bytes',sum(n for a,n in helpers.values()))
        for func,(at,n) in helpers.items():print('  ',hex(at),n,at%64,func[:120])
    return rows
original=symbols('joint9')
for side in ['joint9','ends10','labels11',*options.extra]:
    rows=symbols(side)
    print(side,'walkSpecializations',len(rows),'nonAlias',sum('walk::<false' in name for name in rows),'totalBytes',sum(n for a,n in rows.values()))
    print('address shifts vs joint9', Counter(v[0]-original[name][0] for name,v in rows.items() if name in original).most_common(5))
    print('same sizes vs joint9',sum(v[1]==original[name][1] for name,v in rows.items() if name in original))
    for name,(at,n) in rows.items():
        if 'Rows>::first' in name or '::scan_folded<true, false>' in name:
            print('  ', 'first' if 'Rows>::first' in name else 'scan_folded<true,false>',hex(at),n,at%64)
