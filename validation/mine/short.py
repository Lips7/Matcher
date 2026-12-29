"""A short literal guardrail with longer dictionaries and natural word lengths."""
from pathlib import Path
from collections import Counter
from random import Random
from hashlib import sha256
import sys,unicodedata
source=Path(sys.argv[1])
folder=Path(__file__).resolve().parent
out=folder/'short'/'external'
out.mkdir(exist_ok=True,parents=True)
index=[];plan=[];digest=[];stats=[]
def put(name,b):
    (out/name).write_bytes(b)
    digest.append(sha256(b).hexdigest()+'  '+name)
for file in sorted((source/'inputs').glob('*train.conllu')):
    lang=file.name[:2]
    words=Counter()
    with file.open() as f:
        for line in f:
            if line[0].isdigit():
                i,x,*_=line.split('\t')
                if i.isdigit() and len(x)>=2 and not x.isascii() and all(unicodedata.category(c)[0] in 'LM' for c in x):
                    words[x]+=1
    words=sorted(words,key=lambda x:(-words[x],sha256(x.encode()).digest()))
    for band,offset in [('head',0),('tail',2048)]:
        for n in (12,256,2048):
            terms=words[offset:offset+n]
            assert len(terms)==n
            width=max(len(t.encode()) for t in terms)
            name=f'{lang}-short-{band}{n}'
            b=(source/'data/external'/f'{lang}-common-short.docs').read_bytes()
            put(name+'.docs',b)
            put(name+'.rules',('\n'.join(terms)+'\n').encode())
            rows=b.splitlines()
            plan.extend(f'external/{name}/{op}' for op in ['is_match','find_any'])
            index.append(f'{name}\tliteral\t{len(rows)}\t{n}')
            # Geometric opportunity only, before DFA eligibility and early matches.
            stats.append(f'{name}\t{width}\t{len(rows)}\t{sum(16<len(row)<width+5 for row in rows)}')
put('index.tsv',('\n'.join(index)+'\n').encode())
(folder/'short.sha256').write_text('\n'.join(digest)+'\n')
(folder/'short.tsv').write_text('case\twidth\tdocs\tpotential_zero_stride\n'+'\n'.join(stats)+'\n')
Random(37293).shuffle(plan)
(folder/'plans/short-wide.txt').write_text('\n'.join(plan)+'\n')
