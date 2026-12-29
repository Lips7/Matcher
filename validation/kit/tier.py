from collections import Counter
from hashlib import sha256
from pathlib import Path
import random
import unicodedata
src=Path('inputs')
out=Path('data/external');out.mkdir(parents=True,exist_ok=True)
def load(path):
 sentences=[]
 counts=Counter()
 with path.open() as f:
  for line in f:
   if line.startswith('# text = '):
    text=' '.join(line[9:].split())
    if text:sentences.append(text)
   elif line[0].isdigit():
    idx,w,*_=line.split('\t')
    if idx.isdigit() and len(w)>=2 and not w.isascii() and all(unicodedata.category(ch)[0] in 'LM' for ch in w):
     counts[w]+=1
 return sentences,counts
def digest(s):return sha256(s.encode('utf8')).digest()
def pack(docs,n):
 buf=[]
 for doc in docs:
  buf.append(doc)
  s=' '.join(buf)
  if len(s.encode('utf8'))>=n:
   yield s
   buf=[]
def save(p,rows):p.write_text('\n'.join(rows)+'\n')
manifest=[];checks=[];cases=[];build=[];stats=[]
for f in sorted(src.glob('*train.conllu')):
    lang=f.name.split('_')[0]
    training,freq=load(f);seen={x.casefold() for x in training}
    test,_=load(src/f.name.replace('train','dev'))
    docs=[]
    for t in test:
        if t.casefold() not in seen:
            docs.append(t);seen.add(t.casefold())
    words=sorted(freq,key=lambda w:(-freq[w],digest('dev '+w)))[79:]
    for n in [768,1536,3072]:
        rules=words[:n]
        if len(rules)!=n:continue
        prefixes={w.encode()[:i] for w in rules for i in range(len(w.encode())+1)}
        cols=len(set(''.join(rules).encode()))+1
        budget=len(prefixes)*(1<<(cols-1).bit_length())*4
        for band,width,count in [('medium',450,80),('long',4250,24)]:
            ds=list(pack(docs,width))[:count]
            if not ds:continue
            name=f'{lang}-{band}-dev{n}'
            for suff,ls in [('docs',ds),('rules',rules)]:
                path=out/f'{name}.{suff}'
                save(path,ls)
                checks.append(sha256(path.read_bytes()).hexdigest()+'  '+str(path))
            manifest.append(f'{name}\tliteral\t{len(ds)}\t{n}')
            for api in ['match_ids_into','find_all_into']:
                cases.append(f'external/{name}/{api}')
            if band=='medium':build.append(f'external/{name}/build')
            stats.append(f'{name}\t{len(ds)}\t{sum(len(t.encode()) for t in ds)}\t{budget}\t{int(all(192<=x.encode()[0]<224 for x in rules))}')
random.Random(16933).shuffle(cases)
save(out/'index.tsv',manifest);save(Path('cases.sha256'),checks);save(Path('cases.tsv'),stats)
save(Path('plans/tier.txt'),cases);save(Path('plans/tier-build.txt'),build)
print(len(cases),len(build))
