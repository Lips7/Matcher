"""Offline dictionary and corpus facts, before guarded evidence evaluation. No Matcher execution."""
import csv, re, hashlib, sys
from collections import Counter, defaultdict
from pathlib import Path
here=Path(__file__).resolve().parent
scratch=Path(sys.argv[1]) if len(sys.argv)>1 else Path('/workspace/scratch')
d=scratch/'rethink/mine/compounds/external'
src=scratch/'ongoing/main/solid16/matcher_rs'
norm=dict(x.split('\t') for x in (src/'process_map/NORMALIZE.txt').read_text().splitlines())
def sha(data):return hashlib.sha256(data).hexdigest()
assert all(norm.values())
index={name:(family,int(n),int(size)) for name,family,n,size in csv.reader((d/'index.tsv').open(),delimiter='\t')}
act={r['case']:r for r in csv.DictReader((scratch/'ongoing/diagnosis/notes/final-activation.txt').open(),delimiter=' ')}
seen={}
n=0
with (here/'inputs.tsv').open('w') as f:
    h=csv.writer(f,delimiter='\t',lineterminator='\n')
    h.writerow('key docs unique_docs bytes scalars n1 n2 n3 n4 changed_docs project_docs skipped_lead_bytes keys alphabet stride_dense_bytes dense zero_labels reports occurrences distinct_per_doc docs_no_occurrence max_occ_per_doc vocab_overlap_longer docs_sha256 rules_sha256'.split())
    for lang in ['ar','he','hi']:
        for width in ['long','medium','short']:
            usual_docs=(d/(lang+'-'+width+'-head128.docs')).read_bytes()
            docs=usual_docs.decode().splitlines()
            lens=Counter(len(c.encode()) for doc in docs for c in doc)
            for row in docs:seen.setdefault(row,set()).add((lang,width))
            for freq in ['head','tail']:
                previous=set()
                for size in [128,512,2048]:
                    name=f'{lang}-{width}-{freq}{size}'
                    medium=f'{lang}-medium-{freq}{size}'
                    assert (act[medium]['plan'],act[medium]['index'])==('stable','leads')
                    assert (d/(name+'.docs')).read_bytes()==usual_docs
                    rules=(d/(name+'.rules')).read_bytes()
                    assert (d/(medium+'.rules')).read_bytes()==rules
                    assert index[name]==('mixed',len(docs),size)
                    words={re.sub(r'\{[0-9,]+\}$','',term).replace(r'\b','') for rule in rules.decode().splitlines() for term in re.split(r'[&~|]',rule)}
                    letters=set(''.join(words))
                    assert all(ord(c)<65536 and not c.isascii() and c not in norm for c in letters)
                    assert '' not in words
                    prefixes={s[:i] for s in words for i in range(len(s))}
                    dense_bytes=4*len(prefixes)*(len(letters)+1)
                    leads={s.encode()[0] for s in words}
                    maxlen=max(map(len,words))
                    changed=project=lead_skip=zero=reports=occ=distinct=no_occ=max_occ=0
                    for doc in docs:
                        changed+=any(c in norm for c in doc)
                        project+=any(c in norm and (ord(c)>=65536 or not letters.isdisjoint(norm[c])) for c in doc)
                        lead_skip+=len(doc[:next((i for i,c in enumerate(doc) if c.encode()[0] in leads),len(doc))].encode())
                        if width=='long':assert len(doc.encode())>=4096
                        # Count every occurrence incl. suffixes by extending proper prefixes.
                        # A dense report can deliver >1 pattern on a single ending character.
                        ends=set()
                        unique=set()
                        row_occ=0
                        for i,c in enumerate(doc):
                            if c not in letters:zero+=1;continue
                            p=c
                            j=i+1
                            while True:
                                if p in words:
                                    ends.add(j);unique.add(p);row_occ+=1
                                if p not in prefixes or j>=len(doc):break
                                p+=doc[j];j+=1
                        occ+=row_occ
                        reports+=len(ends)
                        distinct+=len(unique)
                        max_occ=max(max_occ,row_occ)
                        no_occ+=int(not row_occ)
                    assert project==0
                    if width=='long': n+=len(docs)
                    h.writerow([name,len(docs),len(set(docs)),sum(k*v for k,v in lens.items()),sum(lens.values()),*(lens[i] for i in range(1,5)),changed,project,lead_skip,len(words),len(letters),dense_bytes,int(dense_bytes<=2**21),zero,reports,occ,distinct,no_occ,max_occ,len(previous&words),sha(usual_docs),sha(rules)])
                    previous=words
print('Long rows including dictionary reuses',n,'unique docs',sum(any(w=='long' for _,w in v) for v in seen.values()))
print('Docs repeated across bands or sources',sum(len(v)>1 for v in seen.values()))
