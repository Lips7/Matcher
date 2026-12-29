"""Rotate guard, AND, veto and repeat over train-derived words. Keep held-out text."""
from pathlib import Path
from collections import Counter
from hashlib import sha256
from random import Random
import sys,unicodedata

src=Path(sys.argv[1])       # inputs/*.conllu and data/external/ as in replay.py
dest=Path(sys.argv[2])
out=dest/'compounds'/'external'
out.mkdir(exist_ok=True,parents=True)
(dest/'plans').mkdir(exist_ok=True,parents=True)
plans={n:[] for n in ['cjk','other','cjk-batch','other-batch']}
index=[]
digest=[]
def save(name,data):
    (out/name).write_bytes(data)
    digest.append(sha256(data).hexdigest()+'  '+name)
for name in ['zh_gsdsimp','ja_gsd','ko_gsd','ru_gsd','ar_padt','el_gdt','hi_hdtb','he_htb']:
    lang=name[:2]
    group='cjk' if lang in ('zh','ja','ko') else 'other'
    c=Counter()
    with (src/'inputs'/f'{name}-ud-train.conllu').open() as f:
        for line in f:
            if line[0].isdigit():
                idx,w,*_=line.split('\t')
                if idx.isdigit() and 2<=len(w)<=12 and not w.isascii() and all(unicodedata.category(ch)[0] in 'LM' for ch in w):
                    c[w]+=1
    words=sorted(c,key=lambda w:(-c[w],sha256(w.encode()).digest()))
    assert len(words)>4096
    for n in [128,512,2048]:
        for rank,offset in [('head',0),('tail',2048)]:
            rules=[]
            for i,x in enumerate(words[offset:offset+n]):
                y=words[offset+(i*379+29)%n]
                assert x!=y
                rules.append((rf'\b{x}\b',f'{x}&{y}',f'{x}~{y}',x+'{2,}')[i%4])
            for size in ['short','medium','long']:
                k=f'{lang}-{size}-{rank}{n}'
                docs=(src/'data/external'/f'{lang}-common-{size}.docs').read_bytes()
                save(k+'.docs',docs)
                save(k+'.rules',('\n'.join(rules)+'\n').encode())
                index.append(f'{k}\tmixed\t{len(docs.splitlines())}\t{n}')
                for api in ('is_match','find','match_ids_into','find_all_into'):
                    plans[group].append(f'external/{k}/{api}')
                    plans[group+'-batch'].append(f'external/{k}/batch_{api.removesuffix("_into")}')
save('index.tsv',('\n'.join(index)+'\n').encode())
for g,cells in plans.items():
    Random(24713).shuffle(cells)
    (dest/'plans'/f'natural-{g}.txt').write_text('\n'.join(cells)+'\n')
(dest/'compounds.sha256').write_text('\n'.join(digest)+'\n')
