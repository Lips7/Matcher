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
import sys
plans={n:[] for n in ['unseen','unseen-batch','unseen-build']}
stats=[]
manifest=[]
digestlist=[]
for file in sorted(src.glob('*train.conllu')):
 lang=file.name.split('_')[0]
 train,counts=load(file)
 testing,_=load(src/file.name.replace('train','test'))
 seen={s.casefold() for s in train};docs=[]
 for t in testing:
  if t.casefold() not in seen:
   seen.add(t.casefold());docs.append(t)
 words=sorted(counts,key=lambda w:(-counts[w],digest(w)))
 for size,offset in [(192,0),(1024,512)]:
  rules=words[offset:offset+size]
  if len(rules)<size:continue
  for band,ds in [('short',sorted((s for s in docs if 12<=len(s.encode())<=120),key=digest)[:120]),('medium',list(pack(docs,320))[:80]),('long',list(pack(docs,3500))[:24])]:
   if not ds:continue
   name=f'{lang}-{band}-rank{offset}n{size}'
   for suf,rows in [('rules',rules),('docs',ds)]:
    p=out/(name+'.'+suf)
    save(p,rows)
    digestlist.append(sha256(p.read_bytes()).hexdigest()+'  '+str(p))
   manifest.append(f'{name}\tliteral\t{len(ds)}\t{size}')
   stats.append(f'{name}\t{len(ds)}\t{sum(len(t.encode()) for t in ds)}\t{sum(any(w in t for w in rules) for t in ds)}\t{len(set(w.encode()[0] for w in rules))}')
   for api in ['is_match','find','match_ids_into','find_all_into']:
    plans['unseen'].append(f'external/{name}/{api}')
    plans['unseen-batch'].append(f'external/{name}/batch_{api.removesuffix("_into")}')
   if band=='short':plans['unseen-build'].append(f'external/{name}/build')
save(out/'index.tsv',manifest)
save(Path('cases.sha256'),digestlist)
save(Path('cases.tsv'),stats)
for panel,cells in plans.items():
 random.Random(63215).shuffle(cells)
 save(Path('plans')/(panel+'.txt'),cells)
 print(panel,len(cells))
