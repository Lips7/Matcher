"""Build the r2.16 mixed-word reserve panel from local inputs only."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import csv, re

ROOT=Path(__file__).resolve().parent
INPUT=ROOT/'inputs'; OUT=ROOT/'prepared'; DATA=OUT/'data'/'external'
MAP=Path('/workspace/Matcher/matcher_rs/process_map/NORMALIZE.txt')
TREES={'et':'et_edt','fi':'fi_tdt','pl':'pl_pdb','sr':'sr_set','tr':'tr_imst'}
TARGETS=(('short',0,12,120,64),('medium',400,360,540,20),('long',3500,3200,3900,6))

def digest(b): return sha256(b).hexdigest()
def norm_map():
    return dict(line.split('\t',1) for line in MAP.read_text(encoding='utf8').splitlines())
def parse(path):
    data=path.read_text(encoding='utf8'); sentences=[]; toks=[]
    for block in re.split(r'\n\s*\n',data):
        text=next((line[9:] for line in block.splitlines() if line.startswith('# text = ')),None)
        if text is None: continue
        sentences.append(text)
        for line in block.splitlines():
            cols=line.split('\t')
            if len(cols)>=2 and re.fullmatch(r'\d+',cols[0]): toks.append(cols[1])
    return sentences,toks
def selected_vocab(tokens,n,skip=0):
    freq=Counter(t for t in tokens if t and any(c.isalpha() for c in t) and not any(c.isspace() or c in '&|~{}\\\r\n\t' for c in t))
    ranked=sorted(freq,key=lambda t:(-freq[t],-len(t),digest(('reserve-r216\0'+t).encode())))
    out=[]; seen=set()
    for i,t in enumerate(ranked):
        if i<skip: continue
        # Store source spellings at every position. The mixed runner applies
        # NORMALIZE to odd rows; pre-normalizing here would double-transform.
        value=t
        if value in seen or not value or any(c.isspace() or c in '&|~{}\\\r\n\t' for c in value): continue
        out.append(value); seen.add(value)
        if len(out)==n: break
    if len(out)!=n: raise ValueError(f'needed {n} unique terms; got {len(out)}')
    return out
def paragraph_docs(sentences,target,lo,hi,count,tag):
    # Deterministic test-only ordering, independent of any rule-hit or speed outcomes.
    uniq=list(dict.fromkeys(s for s in sentences if s and any(c.isalpha() for c in s)))
    uniq.sort(key=lambda s:digest((tag+'\0'+s).encode()))
    docs=[]; cursor=0
    for d in range(count):
        parts=[]; size=0; tried=0
        while size<lo and tried<len(uniq):
            s=uniq[(cursor+tried)%len(uniq)]; b=len(s.encode('utf8'))
            if b<target//2 and size+b+bool(parts)<=hi:
                parts.append(s); size+=b+(1 if parts[:-1] else 0)
            tried+=1
        cursor=(cursor+tried)%len(uniq)
        if not lo<=size<=hi: raise ValueError(f'{tag} could not assemble doc in {lo}..{hi} bytes')
        docs.append(' '.join(parts))
    return docs
def main():
    mapping=norm_map(); index=[]; cross=[]; provenance=[]; agg=[]
    for lang,stem in TREES.items():
        train,_=parse(INPUT/f'{stem}-ud-train.conllu'); test,_=parse(INPUT/f'{stem}-ud-test.conllu')
        _,tokens=parse(INPUT/f'{stem}-ud-train.conllu')
        trainpath=INPUT/f'{stem}-ud-train.conllu'; testpath=INPUT/f'{stem}-ud-test.conllu'
        provenance.append((lang,trainpath.name,digest(trainpath.read_bytes()),len(train),'train'))
        provenance.append((lang,testpath.name,digest(testpath.read_bytes()),len(test),'test'))
        for band,target,lo,hi,count in TARGETS:
            if band=='short':
                pool=sorted(set(s for s in test if s and any(c.isalpha() for c in s) and lo<=len(s.encode('utf8'))<=hi), key=lambda s:digest((lang+'-short\0'+s).encode()))
                if len(pool)<count: raise ValueError(f'{lang}: only {len(pool)} short source sentences')
                docs=pool[:count]
            else:
                docs=paragraph_docs(test,target,lo,hi,count,f'{lang}-{band}')
            docblob=('\n'.join(docs)+'\n').encode('utf8')
            for n in (48,256):
                rules=selected_vocab(tokens,n,0 if n==48 else 48)
                base=f'{lang}-{band}-r{n}-mixed'; common=f'{lang}-{band}-r{n}'
                (DATA/(base+'.docs')).write_bytes(docblob)
                (DATA/(base+'.rules')).write_bytes(('\n'.join(rules)+'\n').encode('utf8'))
                index.append((base,'mixed',len(docs),n))
                cross.append(('reserve',common,lang,band,f'r{n}',str(len(docs)),str(n),str(sum(map(len,docs)))) )
                agg.append((lang,band,f'r{n}',len(docs),n,len(docblob)-1,min(map(lambda x:len(x.encode('utf8')),docs)),max(map(lambda x:len(x.encode('utf8')),docs)),n//2))
    for name,rows in [('data/external/index.tsv',index),('cross.tsv',cross),('provenance.tsv',provenance),('aggregate.tsv',agg)]:
        with (OUT/name).open('w',encoding='utf8',newline='') as f: csv.writer(f,delimiter='\t',lineterminator='\n').writerows(rows)
    print(f'{len(index)} cases; {len(provenance)//2} sources; {len(index)*2} fixture files; aggregate only')
if __name__=='__main__': main()
