from collections import Counter
from hashlib import sha256
from pathlib import Path
import random
import unicodedata
src=Path('inputs')
out=Path('data/external');out.mkdir(parents=True,exist_ok=True)
sets=['el_gdt','ru_gsd','ar_padt','he_htb','ja_gsd','zh_gsdsimp','ko_gsd','hi_hdtb']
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
manifest=[];plans={k:[] for k in ['real','real-batch','real-build','ascii','real-rest']};stats=[]
def add(case,docs,words,panel):
 save(out/(case+'.docs'),docs);save(out/(case+'.rules'),words)
 manifest.append(f'{case}\tliteral\t{len(docs)}\t{len(words)}')
 apis=['is_match','find','match_ids_into','find_all_into']
 plans[panel].extend(f'external/{case}/{api}' for api in apis)
 if panel=='real':
  plans['real-batch'].extend(f'external/{case}/batch_{api.rstrip("_into") if api.endswith("_into") else api}' for api in ['is_match','find','match_ids','find_all'])
  if case.endswith('short'):plans['real-build'].append(f'external/{case}/build')
 b=sum(len(d.encode()) for d in docs); hits=sum(any(w in d for w in words) for d in docs)
 stats.append(f'{case}\t{len(words)}\t{len(docs)}\t{b}\t{hits}\t{min(len(w.encode()) for w in words)}\t{max(len(w.encode()) for w in words)}')
for n in sets:
 lang=n[:2]
 training,counts=load(src/f'{n}-ud-train.conllu')
 testing,_=load(src/f'{n}-ud-test.conllu')
 seen={s.casefold() for s in training}
 docs=[]
 for t in testing:
  if t.casefold() not in seen:
   seen.add(t.casefold())
   docs.append(t)
 common=sorted(counts,key=lambda w:(-counts[w],digest(w)))
 rare=[w for w in common if counts[w]==1]
 words=[('common',common[:32]),('mid',common[512:600]),('rare',rare[:96])]
 docs_by_len=[('short',sorted((s for s in docs if 12<=len(s.encode())<=110),key=digest)[:127]),('medium',list(pack(docs,300))[:75]),('long',list(pack(docs,4096))[:24])]
 for freq,ws in words:
  for length,ds in docs_by_len:
   assert len(ws)>=32 and len(ds)>0
   add(f'{lang}-{freq}-{length}',ds,ws,'real')
  if freq=='common' and lang in ['ja','zh','he','ru']:
   for shape in ['short','long']:
    texts=(Path('/workspace/scratch/flow/data/external')/f'en-{shape}-frequent.docs').read_text().splitlines()
    texts=[t.encode('ascii',errors='ignore').decode() for t in texts if any(c.isascii() and c.isalpha() for c in t)]
    add(f'{lang}-ascii-{shape}',texts,ws,'ascii')
rng=random.Random(21876)
for name,cells in plans.items():
 if cells:
  rng.shuffle(cells)
  save(Path(name+'.txt'),cells)
save(out/'index.tsv',manifest)
save(Path('data.tsv'),['case\tterms\tdocs\tbytes\tmatched\tminlen\tmaxlen',*stats])
