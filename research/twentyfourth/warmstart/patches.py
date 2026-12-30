"""Check standalone patches on the historical blobs, optionally exercising isolated kernels."""
from hashlib import sha256
import argparse, os, subprocess, tempfile
from pathlib import Path
here=Path(__file__).resolve().parent
repo=Path(os.environ.get("MATCHER_REPO","/workspace/Matcher"))
revision="0cdf6f4f42e97cc44fc64abcaa43e0d0e202515c"

def source(name):
    return subprocess.check_output(["git","-C",str(repo),"show",f"{revision}:matcher_rs/{name}"]).decode()

def patched(base,name):
    tree=base/name
    files=["src/search/dense.rs","src/search/lanes.rs","tests/unit/search/lanes.rs"]
    root=tree/"matcher_rs"
    for rel in files:
        path=root/rel
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_text(source(rel))
    # Work outside the project repository, even when TMPDIR is inside it.
    subprocess.run(["git","init","-q"],cwd=tree,check=True)
    subprocess.run(["git","apply","--whitespace=error",str(here/(name+"-all.patch"))],cwd=tree,check=True)
    contents=[(root/rel).read_text() for rel in files]
    print(name, *(sha256(s.encode()).hexdigest() for s in contents))
    return contents

def combine(four,six):
    dense, lanes, tests=four
    _, blocks, extra=six
    tests=tests.split(source("tests/unit/search/lanes.rs"),1)[1]+extra.split(source("tests/unit/search/lanes.rs"),1)[1]
    dense=dense.split("#[cfg(test)]",1)[0]
    block=blocks[blocks.index('    fn scan_block('):blocks.index('impl Dfa {')]
    lanes=lanes[:lanes.index('impl Index {')].replace('    Backend, Dfa, Index,', '    Dfa,')+"impl PlainBlocks<'_> {\n"+block+lanes[lanes.index('// Round the overlap'):].split('#[cfg(test)]')[0]
    first=source("src/search/first.rs").split('const BLOCK:')[0].split('\n',1)[1]
    assert 'const SMALL_DICTIONARY: usize = 100;' in source('src/search/plan.rs')
    return f'''#![allow(dead_code, unused_imports)]
mod plan {{pub(super) const SMALL_DICTIONARY:usize = 100;}}
{first}
mod dense {{ {dense} }}
use dense::Dfa;
mod lanes {{ {lanes}
#[cfg(test)] mod tests {{
use super::LANES;
{tests}
}}
}}
#[unsafe(no_mangle)]
pub fn test_four(dfa:&Dfa,b:&[u8],full:usize)->usize{{dfa.lane_overlap::<4>(b,full)}}
#[unsafe(no_mangle)]
pub fn test_six(dfa:&Dfa,b:&[u8],full:usize)->usize{{dfa.lane_overlap::<6>(b,full)}}
'''

def test(base,code,name,path):
    body=name+'.rs'
    (base/body).write_text(code)
    command=['rustc','-A','private_interfaces','--edition=2024','--extern','memchr='+str(path.resolve()),body]
    subprocess.run(command+['--test','-o',name],cwd=base,check=True)
    log=subprocess.check_output([str(base/name),'--test-threads=1'],cwd=base,text=True)
    assert 'test result: ok. 3 passed' in log
    print(name,'3 passed')
    subprocess.run(command+['--crate-type=lib','-O','--emit=asm','-o',name+'.s'],cwd=base,check=True)
    # Count only the successful path on this x86_64 rustc. Exclude the cold
    # return for the inactive guard, CFI, labels and failure diagnostics.
    asm=(base/(name+'.s')).read_text()
    for sym in ['test_four','test_six']:
        part=asm.split('\n'+sym+':',1)[1].split('.Lfunc_end',1)[0]
        ops=[line.strip() for line in part.splitlines() if line.startswith('\t') and not line.strip().startswith('.')]
        exits=[i for i,line in enumerate(ops) if line=='retq']
        assert len(exits)==2
        first=next(i for i,line in enumerate(ops) if line.startswith('je\t'))
        hot=ops[:first+1]+ops[exits[0]+1:exits[1]+1]
        print(name,sym,'hot assembled instructions',len(hot),'including one return')

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--memchr',type=Path,help='local libmemchr rlib from the same rustc')
    args=parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        base=Path(tmp)
        four=patched(base,'warm24')
        six=patched(base,'warmblock24')
        thin=patched(base,'thin24')
        assert four[0]==six[0] and four[1:]==thin[1:]
        if args.memchr is not None:
            print(subprocess.check_output(['rustc','--version'],text=True).strip())
            test(base,combine(four,six),'check',args.memchr)
            test(base,combine(thin,six),'thincheck',args.memchr)
if __name__=='__main__':main()
