"""Use naturally cooccurring words for expression rules, separate training and test splits."""
from pathlib import Path
from collections import Counter
from hashlib import sha256
from random import Random
import sys,unicodedata

src=Path(sys.argv[1]);dest=Path(sys.argv[2]);out=dest/'cooccur/data/external'
out.mkdir(parents=True,exist_ok=True);(dest/'plans').mkdir(exist_ok=True)
def key(s):return sha256(s.encode()).digest()
def load(path):
    with path.open() as f:
        for line in f:
            if line.startswith('# text = '):
                text=' '.join(line[9:].split());words=[]
            elif line[0].isdigit():
                idx,w,*_=line.split('\t')
                if idx.isdigit() and 2<=len(w)<=16 and not w.isascii() and all(unicodedata.category(ch)[0] in 'LM' for ch in w):
                    words.append(w)
            elif line=='\n':
                yield text,words
def pack(docs,length,n):
    buf=[];total=0
    for doc in docs:
        buf.append(doc);total+=len(doc.encode())
        if total>=length:
            yield ' '.join(buf)
            buf=[];total=0;n-=1
            if n==0:return
families=('pairs','except','counts','blended')
labels=[];plans={x:[] for x in ['cooccur','cooccur-b','cooccur-guard']}
for file in sorted(src.glob('*train.conllu')):
    name=file.name.split('_')[0]
    train=list(load(file));seen={t.casefold() for t,_ in train}
    count=Counter(w for _,words in train for w in words)
    docs=[]
    for text,_ in load(src/file.name.replace('train','test')):
        if text and text.casefold() not in seen:
            docs.append(text);seen.add(text.casefold())
    near=Counter()
    for _,words in train:
        for a,b in zip(words,words[1:]):
            if a.casefold()!=b.casefold():near[a,b]+=1
    taken=set();pairs=[]
    for a,b in sorted(near,key=lambda p:(-near[p], key(' '.join(p)))):
        if a not in taken and b not in taken:
            pairs.append((a,b));taken.update([a,b])
            if len(pairs)==512:break
    for length in (480,1536,5120):
        texts=list(pack(docs,length,36 if length<1000 else 18))
        if not texts:continue
        for family in families:
            rules=[]
            for i,(a,b) in enumerate(pairs):
                rel=family if family!='blended' else ['pairs','guard','counts','except','simple'][i%5]
                rules.append(dict(pairs=a+'&'+b,except_=a+'~'+b,counts=a+'{2,}',guard=r'\b'+a+r'\b',simple=a)[rel if rel!='except' else 'except_'])
            case=f'{name}-{length}-{family}';prefix=f'external/{case}/'
            (out/(case+'.rules')).write_text('\n'.join(rules)+'\n')
            (out/(case+'.docs')).write_text('\n'.join(texts)+'\n')
            labels.append(f'{case}\tmixed\t{len(texts)}\t{len(rules)}')
            plans['cooccur'].append(prefix+'find')
            plans['cooccur-b'].append(prefix+'batch_find')
            if family=='blended':
                for api in ('is_match','match_ids_into','find_all_into'):
                    plans['cooccur-guard'].append(prefix+api)
(out/'index.tsv').write_text('\n'.join(labels)+'\n')
for k,keys in plans.items():
    Random(46471).shuffle(keys)
    (dest/'plans'/(k+'.txt')).write_text('\n'.join(keys)+'\n')
    print(k,len(keys))
