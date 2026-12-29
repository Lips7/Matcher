"""Verify the normalization and dense alias budgets of natural mixed expressions."""
from argparse import ArgumentParser
from pathlib import Path
import re

parser=ArgumentParser(description=__doc__)
parser.add_argument('--data',type=Path,required=True)
parser.add_argument('--repo',type=Path,default=Path('/workspace/Matcher'))
args=parser.parse_args()
mapping=dict(s.split('\t',1) for s in (args.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if s)
def norm(s):
    return ''.join(mapping.get(c,c) for c in s)
def terms(expr):
    for term in re.split('[&~]',expr):
        word=re.sub(r'\{2,\}$','',term).removeprefix(r'\b').removesuffix(r'\b')
        assert word and not any(c in word for c in '\\{}|')
        yield word
source=args.data/'external'
print('Dictionary, unstable raw terms, keys, initials, minimum initials, dense normalized key bytes, eligible alias budget')
for path in sorted(source.glob('*-medium-*.rules')):
    lang,_,rank=path.stem.split('-')
    rules=path.read_text().splitlines()
    assert all((source/path.name.replace('medium',band)).read_text().splitlines()==rules for band in ('short','long'))
    raw=set(w for item in rules[::2] for w in terms(item))
    edits=sum(w!=norm(w) for w in raw)
    keys=sorted(set(norm(w) for item in rules for w in terms(item)))
    size=4*(len(set(''.join(keys)))+1)*len({w[:i] for w in keys for i in range(len(w))})
    starts=len({w[0] for w in keys})
    if lang in ('ja','zh'):
        assert not edits and starts>=len(keys)//4 and len({w[-1] for w in keys})>1
        assert all(6<=len(b)<=64 and b[0]>>4==14 and b[3]>>4==14 for b in map(str.encode,keys))
    print(f'{lang}-{rank}',edits,len(keys),starts,len(keys)//4,size,
          bool(edits) and size<=2<<20 and not keys[len(keys)//2][0].isascii())
