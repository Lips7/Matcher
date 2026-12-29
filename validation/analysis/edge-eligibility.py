"""Measure actual neighboring word classes at guarded lexical occurrences."""
from pathlib import Path
from collections import Counter, defaultdict
import argparse,re
a=argparse.ArgumentParser(description=__doc__)
a.add_argument('--repo',type=Path,default=Path('/workspace/Matcher'))
a.add_argument('--scratch',type=Path,default=Path('/workspace/scratch'))
a.add_argument('--flags',type=Path,default=next(Path('/workspace/scratch/base-target/release/build/matcher_rs').glob('*/out/word_edges.bin'),None))
x=a.parse_args()
edge=x.flags.read_bytes()
assert len(edge)==0x110000
tr=dict(s.split('\t',1) for s in (x.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines() if s)
def fold(s):return ''.join(tr.get(c,c) for c in s)
def classify(d,terms):
    if not terms:return Counter()
    counts=Counter()
    starts=set();ends=set()
    for token in terms:
        i=d.find(token)
        while i>=0:
            j=i+len(token)
            left=ord(d[i-1]) if i else 0
            right=ord(d[j]) if j<len(d) else 0
            a=bool(edge[left]&edge[ord(token[0])]&1);b=bool(edge[right]&edge[ord(token[-1])]&1)
            counts['hits']+=1
            counts['leftfails']+=a
            counts['rightfails']+=b
            counts['reject']+=a or b
            counts['rightskipswide']+=b and left>=128
            counts['leftskipswide']+=a and right>=128
            counts['bothascii']+=left<128 and right<128
            counts['repeatend']+=j in ends
            counts['repeatstart']+=i in starts
            starts.add(i);ends.add(j)
            i=d.find(token,i+1)
    counts['rows']+=1
    return counts
roots={'novel':'continuum/unstable/novel','language':'continuum/unstable/language','natural':'rethink/mine/compounds','rules':'horizon/scope-log/ordinary'}
summary=defaultdict(Counter)
for p,folder in roots.items():
    path=x.scratch/folder/'external'
    for row in (path/'index.tsv').read_text().splitlines():
        case,scope,nd,nw=row.split('\t')
        assert scope=='mixed'
        lg,band,kind=case.split('-',2)
        terms=[set(),set()]
        for i,r in enumerate((path/f'{case}.rules').read_text().splitlines()):
            for a in re.split('[&~|]',r):
                if '\\b' not in a:continue
                word=re.sub(r'\{[^}]*\}$','',a)
                assert word.startswith('\\b') and word.endswith('\\b')
                key=word[2:-2]
                if i%2:key=fold(key)
                assert key
                terms[i%2].add(key)
        if not any(terms):continue
        for doc in (path/f'{case}.docs').read_text().splitlines():
            c=classify(doc,terms[0])
            if terms[1]:c.update(classify(fold(doc),terms[1]))
            for g in ['all',p,p+'-'+band]+([p+'-'+lg] if p=='natural' else []):
                summary[g].update(c)
    print('finished',p,flush=True)
fields='hits leftfails rightfails reject rightskipswide leftskipswide bothascii repeatend repeatstart'
print('group',fields)
for group,v in sorted(summary.items()):
    print(group,*(v[k] for k in fields.split()))
