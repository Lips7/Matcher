"""Search added patch lines in each archive for earlier trials of the same proof."""
import re
import sys
import subprocess
from pathlib import Path

repo = Path(sys.argv[1])
def git(*argv, data=None):
    return subprocess.run(['git', '-C', repo, *argv], check=True, input=data,
                          stdout=subprocess.PIPE).stdout

catalog = {}
for no in range(1, 17):
    ref = 'archive/matcher-ongoing-%02d'%no + ('-release' if no == 16 else '')
    sha = git('rev-parse', ref+'^{commit}').decode().strip()
    count = 0
    for line in git('ls-tree','-r',sha,'--','validation').decode().splitlines():
        head, name = line.split('\t',1)
        if not name.endswith('.patch'): continue
        count += 1
        catalog.setdefault(head.split()[2],[]).append(f'{ref}:{name}')
    print(ref,sha,count)
data = git('cat-file','--batch',data=''.join(sha+'\n' for sha in catalog).encode())
i = 0
terms = re.compile(r'single_posting_literals|subscribers\.len\(\)\s*==\s*.*rules\.len|FoldedLiterals|folded_literals\b|(?:literal|word).*\bjoint_fold\(|\bjoint_fold\(.*(?:literal|word)|\b(?:literal_only|literal_exists)\b.*\b(?:remap|combined)\b')
matches = 0
for sha, names in catalog.items():
    j = data.index(b'\n',i)
    actual, kind, length = data[i:j].decode().split()
    assert kind=='blob' and sha==actual
    size = int(length)
    lines = data[j+1:j+1+size].decode(errors='replace').splitlines()
    i = j+2+size
    for line in lines:
        if not line.startswith('+') or not terms.search(line): continue
        print(names[0],line[:200])
        matches += 1
assert i==len(data)
print('patches',sum(map(len,catalog.values())),'unique',len(catalog),'added lines matching query',matches)
for term in ('group.single_posting_literals()', 'first_group && group.single_posting_literals()',
             'self.subscribers.len() == self.rules.len()'):
    print(term)
    print(git('log','--abbrev=8','--format=%h %s','-S'+term,'7859a5c6','--','matcher_rs/src').decode().strip())
