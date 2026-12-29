"""Use independent training ranks, scope mixes, vetoes and low-hit controls."""
from pathlib import Path
import random, hashlib
e=Path(__file__).resolve().parent
import argparse
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--hold', type=Path, default=Path('/workspace/scratch/horizon/hold/data'),help='prepared hold data directory containing external/')
parser.add_argument('--out', type=Path, default=e, help='output directory for generated files')
args=parser.parse_args()
p=args.hold/'external'
e=args.out
d=e/'crossdata/external'
d.mkdir(exist_ok=True,parents=True)
index=[]; cells=[]; checks=[]
def write(path,payload):
    path.write_bytes(payload)
    checks.append(hashlib.sha256(payload).hexdigest()+'  '+path.name)
for lang in ['pt','sv','ro']:
    terms=list(dict.fromkeys(w.lower() for w in (p/f'{lang}-short-large.rules').read_text().splitlines() if w.isalpha() and w.isascii()))
    for length in ['short','medium','long']:
        docs=(p/f'{lang}-{length}-large.docs').read_bytes()
        for rank, start in [('head',0), ('mid',512), ('tail',len(terms)-384)]:
            words=terms[start:start+384]
            assert len(words)==384
            a,b,c=words[:128],words[128:256],words[256:]
            random.Random(921).shuffle(c)
            for kind,symbol in [('positive','&'),('veto','~')]:
                name=f'{lang}-{length}-{rank}-{kind}'
                rules=[u+'|'+v+symbol+w for u,v,w in zip(a,b,c)]
                write(d/f'{name}.docs',docs)
                write(d/f'{name}.rules',('\n'.join(rules)+'\n').encode())
                index.append(f'{name}\tmixed\t{len(docs.splitlines())}\t{len(rules)}')
                cells.extend([f'external/{name}/{api}' for api in ('is_match','find_any')])
write(d/'index.tsv', ('\n'.join(index)+'\n').encode())
random.Random(721).shuffle(cells)
(e/'cross.txt').write_text('\n'.join(cells)+'\n')
(e/'cross.sha256').write_text('\n'.join(checks)+'\n')
