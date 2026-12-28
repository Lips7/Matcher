from pathlib import Path
import re,hashlib,random
from collections import Counter
r=Path(__file__).resolve().parent
h=r.parents[1]
d=r/'data/external'
d.mkdir(parents=True,exist_ok=True)
def digest(s):return hashlib.sha256(s.encode()).hexdigest()
def corpus(code,split):
    path=r/'inputs'/f'{code}-ud-{split}.conllu'
    assert hashlib.sha256(path.read_bytes()).hexdigest()+'  '+path.name in (r/'inputs.sha256').read_text().splitlines()
    return [' '.join(l[9:].split()) for l in path.read_text().splitlines() if l.startswith('# text = ') and l[9:].strip()]
def pack(docs,size):
    p=[]
    for line in docs:
        p.append(line)
        if len(' '.join(p).encode())>=size:
            yield ' '.join(p)
            p.clear()
index=[];plans=[];manifest=[]
for code in ('da_ddt','id_gsd','tr_imst','cs_cac'):
    training=corpus(code,'train')
    seen={s.casefold() for s in training}
    test=[]
    for line in corpus(code,'test'):
        if line.casefold() not in seen:
            seen.add(line.casefold());test.append(line)
    counts=Counter(word for line in training for word in re.findall(r'[^\W\d_]{4,}',line) if word.isalpha())
    top=sorted(counts,key=lambda w:(-counts[w],digest(w)))
    sets=[('norm',top[:256]),('midrank',top[512:640]),('infrequent',sorted((w for w in top if counts[w]==1),key=digest)[:128])]
    for size,rows in [('medium',list(pack(test,300))[:75]),('long',list(pack(test,4096))[:24])]:
        for band,words in sets:
            assert len(rows)>=6 and len(words)>=128
            name=code[:2]+'-'+size+'-'+band
            index.append(f'{name}\tnormalize\t{len(rows)}\t{len(words)}')
            for ext,arr in [('docs',rows),('rules',words)]:
                text='\n'.join(arr)+'\n';(d/(name+'.'+ext)).write_text(text)
                manifest.append(digest(text)+'  '+name+'.'+ext)
            for query in ('find','batch_find','find_all_into','match_ids_into','is_match'):
                plans.append(f'external/{name}/{query}')
(d/'index.tsv').write_text('\n'.join(index)+'\n')
(r/'data.sha256').write_text('\n'.join(manifest)+'\n')
random.Random(656).shuffle(plans)
(h/'plans/unseen.txt').write_text('\n'.join(plans)+'\n')
(h/'plans/unseen-first.txt').write_text('\n'.join(k for k in plans if k.endswith('find'))+'\n')
