"""Fresh dev texts, dependency-linked terms and surface forms from the training split."""
from pathlib import Path
from collections import defaultdict,Counter
import hashlib, csv, re
root=Path(__file__).resolve().parent
reserve=root.parents[1]/'twentyfifth/reserve'
out=root/'data/external';out.mkdir(parents=True,exist_ok=True)
def digest(s):return hashlib.sha256(s.encode()).hexdigest()
def docs(path):
    return [s[9:] for s in path.read_text().splitlines() if s.startswith('# text = ')]
def rank(freq):
    return sorted(freq,key=lambda k:(-freq[k],digest(str(k))))
def clean(s):return s and s.isalpha() and len(s)>1
def lexicon(path):
    forms=defaultdict(Counter);counts=Counter();links=Counter()
    for block in path.read_text().split('\n\n'):
        nodes={}
        for line in block.splitlines():
            cols=line.split('\t')
            if len(cols)!=10 or not cols[0].isdigit():continue
            i,word,lemma,tag,_,_,parent,_,_,_=cols
            if tag not in ('NOUN','VERB','PROPN','ADJ','ADV') or not clean(word) or not clean(lemma):continue
            forms[lemma][word]+=1;counts[lemma]+=1;nodes[i]=(lemma,parent)
        for lemma,parent in nodes.values():
            if parent in nodes and nodes[parent][0]!=lemma:links[tuple(sorted((lemma,nodes[parent][0])))]+=1
    words={lemma:'|'.join(rank(c)[:3]) for lemma,c in forms.items()}
    return [words[k] for k in rank(counts)], [words[x]+'&'+words[y] for x,y in rank(links)]
def selections(pool):
    short=[s for s in pool if 12<=len(s.encode())<=120][:64]
    used=set(short);medium=[];current=[]
    for s in pool:
        if s in used or len(s.encode())>180:continue
        current.append(s)
        if len(' '.join(current).encode())>=360:
            medium.append(' '.join(current));current=[]
            if len(medium)==20:break
    assert len(short)==64 and len(medium)==20
    return [('short',short),('medium',medium)]
index=[];matrix=[]
for name,sha in csv.reader((root/'sources.tsv').open(),delimiter='\t'):
    lang=name[:2];source=root/'inputs'/name
    assert hashlib.sha256(source.read_bytes()).hexdigest()==sha
    train=reserve/'inputs'/name.replace('-dev.','-train.')
    test=reserve/'inputs'/name.replace('-dev.','-test.')
    old=set(docs(train)+docs(test))
    pool=sorted(set(docs(source))-old,key=lambda s:digest('first-proofs-v1'+s))
    single,dual=lexicon(train)
    for band,texts in selections(pool):
        for size in (64,256):
            for label in ('links','blend'):
                rules=dual[:size] if label=='links' else [t for i in range(0,size//2,2) for t in (single[i],single[i+1],dual[i],dual[i+1])]
                assert len(rules)==size
                case=f'{lang}-{band}-{label}{size}-mixed'
                index.append((case,'mixed',len(texts),size))
                for ext,items in [('rules',rules),('docs',texts)]:
                    blob='\n'.join(items)+'\n';(out/(case+'.'+ext)).write_text(blob)
                    matrix.append((case,ext,len(items),len(blob.encode()),digest(blob)))
for f,rows in [(out/'index.tsv',index),(root/'matrix.tsv',matrix)]:
    with f.open('w') as h:csv.writer(h,delimiter='\t',lineterminator='\n').writerows(rows)
