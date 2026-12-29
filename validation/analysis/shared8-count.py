"""Static row budgets and source lengths for shared8. No timed workers."""
import argparse
import collections
from pathlib import Path
import re
import sys

ap = argparse.ArgumentParser(description=__doc__)
ap.add_argument('--repo', type=Path, default=Path('/workspace/Matcher'))
ap.add_argument('--scratch', type=Path, default=Path('/workspace/scratch'))
ap.add_argument('--runs', type=Path, default=Path(__file__).resolve().parent / 'final/runs')
x = ap.parse_args()
norm = dict(line.split('\t', 1) for line in
            (x.repo / 'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if line)
def folded(s):
    return ''.join(norm.get(c,c) for c in s)
def rows(words):
    alpha = len(set(''.join(words)))
    n = len({w[:i] for w in words for i in range(len(w))})
    return (alpha + 1) * n * 4
def verify_splits(words):
    ascii_terms = [w for w in words if w.isascii()]
    wide = [w.encode() for w in words if not w.isascii()]
    if not all(all(b > 127 for b in w) for w in wide):
        return False
    if not all(6 <= len(w) <= 64 and w[0] >> 4 == 14 and w[3] >> 4 == 14 for w in wide):
        return False
    if len({w[:3] for w in wide}) < min(len(wide)//4,1024):
        return False
    if len({w.decode()[-1] for w in wide}) == 1:
        return False
    if ascii_terms and len(ascii_terms) < 2:
        return False
    def h(w):
        key = (int.from_bytes(w[:6], 'little') << 16 if len(w)<9
               else int.from_bytes(w[:8], 'little') ^ (w[8] << 24))
        return (key * 0x9e3779b97f4a7c15 % (1 << 64)) >> (64 - 4 - (len(wide)-1).bit_length())
    return max(collections.Counter(map(h,wide)).values()) <= 64
for panel,path in [('unseen','continuum/main/unseen/data'), ('shift','ongoing/sixth/shift/data')]:
    p = x.scratch / path / 'external'
    names = list(sorted(p.glob('*-short-*.rules')))
    over = 0
    for f in names:
        w = f.read_text().splitlines()
        if rows(w) <= 2**21:
            continue
        over += 1
        prefix = verify_splits(w)
        width = 1 << len(set(''.join(w).encode())).bit_length()
        limit = 4 * width * (1 + sum(len(t.encode()) for t in w))
        print(panel,f.stem,rows(w),'prefix/split',prefix,'byte DFA upper bound',limit)
        if not prefix:
            assert any(t[0].isascii() for t in w) and limit <= 10 * 2**20
    print(panel,'over budget',over,'/',len(names))
p = x.scratch / 'recover-panel/target/bench-data'
for size in (128,1024,4096,32768):
    w = (p / f'zh-{size}.txt').read_text().splitlines()
    print('core zh',size,'prefix',verify_splits(w))
    if size in (1024,4096):
        w.extend((p / f'en-{size}.txt').read_text().splitlines())
        print('mixed',2*size,'split',verify_splits(w))
p = x.scratch / 'rethink/mine/compounds/external'
for name in ('ko-short-head2048','ko-short-tail2048','ko-short-tail512','el-short-tail2048'):
    rules=(p / (name+'.rules')).read_text().splitlines()
    terms=[s.replace(r'\b','') for r in rules for s in re.split('[&~|]',re.sub(r'\{[0-9,]*\}', '', r))]
    keys=[folded(w) for w in terms]
    print('normalized rows',name,rows(keys),'budget',2**21)
    for width in ('short','medium','long'):
        docs=(p / (name.replace('short',width)+'.docs')).read_text().splitlines()
        lens=[len(d.encode()) for d in docs]
        print(' ',width,'below 384',sum(z<384 for z in lens),'<=512',sum(z<=512 for z in lens),'of',len(lens))
sys.path.insert(0,str(x.repo / 'scripts/perf'))
import native_report as n
for panel in ('natural-cjk','natural-cjk-batch'):
    plan={};base={}
    d=n.read(x.runs/(panel+'-aa.tsv'),plan=plan,baselines=base)
    for widths in [['short'],['short','medium'],['short','medium','long']]:
        sub=[k for k in d if re.search(r'external/ko-('+'|'.join(widths)+')-(head|tail)2048/',k)]
        frac=sum(base[k][1][0] for k in sub)/sum(v[1][0] for v in base.values())
        print(panel,widths,len(sub),len(d),f'unit {frac:.2%}')
