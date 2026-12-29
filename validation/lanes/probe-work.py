"""Input-side exposure of the direct prefix, assuming stable lowercase ASCII terms.
These independent checks bound eligibility; they do not predict retirement or timings.
"""
from pathlib import Path
from collections import Counter
import re
e=Path(__file__).resolve().parent
import argparse
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--horizon', type=Path, default=Path('/workspace/scratch/horizon'))
parser.add_argument('--repo', type=Path, default=Path('/workspace/Matcher'))
parser.add_argument('--out', type=Path, default=e)
args=parser.parse_args()
h=args.horizon
e=args.out
m=dict(line.split('\t',1) for line in (args.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines() if line)
def normalize(doc):
    return ''.join(m.get(c,c) for c in doc)
def evaluate(flat,terms):
    return any((x in flat or y in flat) and (z in flat if op=='&' else z not in flat) for x,y,op,z in terms)
print('name\tdocs\tany_full\tany_prefix\traw_prefix\tfold_prefix\tkeys\tkeys_no_prefix\tprefix_bytes\tkey_replay_upper_bound')
for kind,folder in [('choices',h/'scope-log/ordinary/external'), ('positive',h/'early/variety/external'), ('head-positive',e/'crossdata/external'), ('mid-positive',e/'crossdata/external'),('tail-positive',e/'crossdata/external'), ('head-veto',e/'crossdata/external'),('mid-veto',e/'crossdata/external'), ('tail-veto',e/'crossdata/external')]:
    groups={}
    for p in sorted(folder.glob(f'*-{kind}.rules')):
        c=groups.setdefault('all' if kind=='positive' else p.stem.split('-')[1],Counter())
        terms=[re.fullmatch(r'([a-z]+)\|([a-z]+)([&~])([a-z]+)',r).groups() for r in p.read_text().splitlines()]
        raw=[r for r in terms[0::2] if r[2]=='&']; fold=[r for r in terms[1::2] if r[2]=='&']
        for doc in p.with_suffix('.docs').read_text().splitlines():
            probe=doc.encode()[:256].decode(errors='ignore')
            prefix_raw=evaluate(probe,raw); prefix_fold=evaluate(probe.encode().lower().decode(),fold)
            direct=prefix_raw or prefix_fold
            any_full=evaluate(doc,terms[0::2]) or evaluate(normalize(doc),terms[1::2])
            assert not direct or any_full
            key=next((i for i,ch in enumerate(probe) if not ch.isascii() and ch in m),None)
            c.update(docs=1,any_full=any_full,any_prefix=direct,raw_prefix=prefix_raw,fold_prefix=prefix_fold,keys=key is not None,keys_no_prefix=key is not None and not direct,prefix_bytes=len(probe.encode()),key_replay_upper_bound=len(probe[key:].encode()) if key is not None else 0)
    for k,c in sorted(groups.items()):
        print(kind+'-'+k,*c.values(),sep='\t')
