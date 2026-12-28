"""Build four independent UTF-8 panels from UD r2.16 trained word frequencies."""
from pathlib import Path
from collections import Counter
from hashlib import sha256
from urllib.request import urlopen
base=Path(__file__).resolve().parent
data=base/'data'/'external'
data.mkdir(parents=True,exist_ok=True)
src=base/'inputs'
src.mkdir(exist_ok=True)
checks={n:h for h,n in [x.split() for x in (base/'sources.sha256').read_text().splitlines()]}
index=[]
for name,project in [('ja_gsd','Japanese-GSD'),('ko_gsd','Korean-GSD'),('hi_hdtb','Hindi-HDTB'),('ta_ttb','Tamil-TTB')]:
    def read(split):
        f=src/f"{name}-ud-{split}.conllu"
        if not f.exists():
            f.write_bytes(urlopen(f'https://raw.githubusercontent.com/UniversalDependencies/UD_{project}/r2.16/{f.name}',timeout=120).read())
        assert sha256(f.read_bytes()).hexdigest()==checks[f.name]
        yield from f.open()
    seen=set()
    counts=Counter()
    for line in read('train'):
        if line.startswith('# text = '):seen.add(line[9:].strip())
        if not line[0].isdigit():continue
        idx,t,*_=line.split('\t')
        if idx.isdecimal() and 2<=len(t) and len(t.encode())<=64 and all(len(c.encode())==3 for c in t[:2]):
            counts[t]+=1
    words=sorted(counts,key=lambda t:(-counts[t],t))
    docs=[]
    for line in read('test'):
        if line.startswith('# text = '):
            t=line[9:].strip()
            if t and t not in seen:
                seen.add(t)
                docs.append(t)
    def pack(limit):
        buf=[]
        for t in docs:
            buf.append(t)
            if len(' '.join(buf).encode())>=limit:
                yield ' '.join(buf)
                buf.clear()
    for label,rows in [('short',[doc for doc in docs if len(doc.encode())<=150][:96]),('medium',list(pack(470))[:72]),('long',list(pack(3000))[:24])]:
        if not rows:continue
        for rank,rules in [('top',words[:128]),('middle',words[512:1024]),('large',words[:4096])]:
            if len(rules)<128:continue
            case=f"{name[:2]}-{label}-{rank}"
            for ext,lines in [('rules',rules),('docs',rows)]:
                (data/f"{case}.{ext}").write_text('\n'.join(lines)+'\n')
            index.append(f'{case}\tliteral\t{len(rows)}\t{len(rules)}')
            if label=='short':
                print(case,len(rows),len(rules),len(set(t[0] for t in rules)),len(set(t[:2] for t in rules)),min(map(lambda t:len(t.encode()),rules)))
(data/'index.tsv').write_text('\n'.join(index)+'\n')
for ext,apis in [('single','is_match find_any find match_ids match_ids_into find_all find_all_into'),('batch','batch_is_match batch_find_any batch_find batch_match_ids batch_find_all')]:
    (base/f'{ext}.txt').write_text(''.join('external/'+row.split()[0]+'/'+q+'\n' for row in index for q in apis.split()))
