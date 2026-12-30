"""Full proof for each external query, using independent source offsets from book.py."""
import csv,sys,struct,re
from pathlib import Path
from book import view,first,fold,SEED,u64,proof_case
root=Path(__file__).resolve().parent
data=Path(sys.argv[1])/'external'
mapping=dict(line.split('\t',1) for line in (Path(sys.argv[2])/'matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
print('cell\tunits_per_pass\tproof')
for key,mode,n,r in sorted(csv.reader((data/'index.tsv').open(),delimiter='\t')):
    texts=(data/(key+'.docs')).read_text().split('\n')
    if texts[-1]=='':texts.pop()
    rules=(data/(key+'.rules')).read_text().splitlines()
    assert mode=='mixed' and len(texts)==int(n) and len(rules)==int(r)==128
    parsed=[]
    digest=fold(SEED,u64(len(rules)))
    for i,rule in enumerate(rules):
        a,op,b=re.split('([&~|])',rule)
        guarded=a.startswith('\\b')
        if guarded:a=a[2:-2]
        assert a.isalpha() and b.isalpha()
        encoded=rule.encode()
        meta=struct.pack('<HBQ',4*(i%2),1,len(encoded))+encoded
        digest=fold(digest,struct.pack('<I',i)+meta)
        parsed.append((a,guarded,op,b,meta))
    result=SEED
    for text in texts:
        doc=text.encode()
        result=fold(result,u64(len(doc))+doc)
        views=[view(text,{}),view(text,mapping)]
        segments=[]
        for i,(a,g,op,b,meta) in enumerate(parsed):
            path=views[i%2]
            lft=first(path,a,g)
            rhs=first(path,b)
            if op=='|':
                hits=[pair for pair in (lft,rhs) if pair is not None]
                if not hits:continue
                left,right=min(hits)
            elif op=='&':
                if not (lft and rhs):continue
                left,right=min(lft[0],rhs[0]),max(lft[1],rhs[1])
            else:
                if not lft or rhs:continue
                left,right=lft
            segments.append(struct.pack('<IQQ',i,left,right)+meta)
        result=fold(result,u64(len(segments))+b''.join(segments))
    proof=f'{fold(digest,u64(result)):016x}'
    if 'Compound' in key:assert proof==proof_case(rules,texts,mapping)[-1]
    for api in ('is_match','batch_is_match'):print(f'external/{key}/{api}\t{n}\t{proof}')
