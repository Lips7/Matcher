"""Expand the 8-document eligibility sample to every row of the 108 main fixtures and 12 software controls."""
import csv
from collections import Counter
from hashlib import sha256
from pathlib import Path
import sys,re
from contact import Contact

here=Path(__file__).resolve().parent
scratch=Path(sys.argv[1]) if len(sys.argv)>1 else here.parents[2]
repo=Path(sys.argv[2]) if len(sys.argv)>2 else scratch.parent/'Matcher'
edges=(scratch/'ongoing/ninth/adjacent/cached/debug/build/matcher_rs/3fc3713ddf251334/out/word_edges.bin').read_bytes()
assert sha256(edges).hexdigest()=='85de17475c33c1722f69abbfd39b22fdce76a0be2621544bf4c518962acb8e71'
mapping=(repo/'matcher_rs/process_map/NORMALIZE.txt').read_bytes()
assert sha256(mapping).hexdigest()=='213d1eb579b7b88cdd1ddf6eb20234c66d3a958b58e8c07bfc799ab85dae3ca3'
fold=str.maketrans(dict(line.split('\t',1) for line in mapping.decode().splitlines()))
lower=str.maketrans('ABCDEFGHIJKLMNOPQRSTUVWXYZ','abcdefghijklmnopqrstuvwxyz')
folders=('continuum/unstable/novel','horizon/scope-log/ordinary','flow/data',
         'flow/confirm-log/work/data','horizon/hold/data','ongoing/tenth/held/data')
files={p.stem:p for d in folders for p in (scratch/d/'external').glob('*.rules')}
with (scratch/'ongoing/twelfth/early/coverage.tsv').open() as source:
    eligible={r['name']:r for r in csv.DictReader(source,delimiter='\t')
              if int(r['eligible'])}
assert len(eligible)==120 and set(eligible)<=files.keys()

def compile_rules(lines):
    """Only the generated forms in these 108 dictionaries, with at most two conditions."""
    terms={}
    rules=[]
    for i,rule in enumerate(lines):
        if '~' in rule:continue
        raw=i%2==0
        ids=[]
        for part in rule.split('&'):
            need=2 if part.endswith('{2,}') else 1
            options=[]
            for word in part.removesuffix('{2,}').split('|'):
                guard=word.startswith(r'\b')
                if guard:
                    assert word.endswith(r'\b')
                    word=word[2:-2]
                assert word.isalpha() and edges[ord(word[0])]&edges[ord(word[-1])]&1
                if raw:
                    if word.translate(fold)!=word.translate(lower): continue
                else:
                    word=word.translate(fold)
                    assert word.translate(fold)==word
                options.append((word,guard))
            assert need==1 or len(options)<=1
            ident=raw,need,tuple(options)
            ids.append(terms.setdefault(ident,len(terms)))
        assert 1<=len(ids)<=2
        rules.append(ids)
    return list(terms),rules

def first_possible(text,ascii_folded,terms,rules):
    ready=[]
    for raw,need,options in terms:
        doc=text if raw else ascii_folded
        best=0
        for w,g in options:
            i=doc.find(w)
            if i<0:continue
            if need==2:
                assert not g
                i=doc.find(w,i+1)
                if i<0:continue
            if g:
                left,right=(1,1) if raw else (2,4)
                while i>=0:
                    j=i+len(w)
                    if (not i or not edges[ord(text[i-1])]&left) and (j==len(text) or not edges[ord(text[j])]&right):
                        break
                    i=doc.find(w,i+1)
                if i<0:continue
            if not best or i+len(w)<best:best=i+len(w)
        ready.append(best)
    at=len(text)+1
    for r in rules:
        a,b=ready[r[0]],ready[r[-1]]
        if a and b and max(a,b)<at: at=max(a,b)
    return at if at<=len(text) else None

rows=[]
for name,reference in sorted(eligible.items()):
    p=files[name]
    q=p.with_suffix('.docs')
    docs=q.read_text().splitlines()
    terms,rules=compile_rules(p.read_text().splitlines())
    keys=[t.replace(r'\b','').removesuffix('{2,}').translate(fold)
          for line in p.read_text().splitlines() for t in re.split('[&~|]',line)]
    assert all(k.isalpha() for k in keys)
    contact=Contact(keys,fold)
    sampled={len(docs)*(2*i+1)//16 for i in range(8)}
    sample=Counter()
    total=Counter()
    limit=128 if int(reference['remappedSets']) else 512
    for idx,text in enumerate(docs):
        n=len(text.encode())
        if n>limit: continue
        rawfold=text.translate(lower)
        at=first_possible(text,rawfold,terms,rules)
        dirty=rawfold!=text.translate(fold)
        restart=dirty and not at
        if restart:contact.add(text)
        row=dict(eligible=1,edits=dirty,proof=at is not None,fallback=restart,
                 totalBytes=n,earlyBytes=len(text[:at].encode()) if at else n,
                 fallbackBytes=n if restart else 0)
        total.update(row)
        if idx in sampled:sample.update(row)
    for key,x in sample.items():
        assert x==int(reference[key]),(name,key,x,reference[key])
    obs=total['totalBytes']
    extra=total['earlyBytes']+total['fallbackBytes']-obs
    assert total['fallback']==contact.counts['contacts_checked']
    rows.append(dict(name=name,**contact.counts,docs=len(docs),limit=limit,**total,extraBytes=extra,
                docs_sha256=sha256(q.read_bytes()).hexdigest(),rules_sha256=sha256(p.read_bytes()).hexdigest()))
for file,held,count in [('opportunities.tsv',False,108),('software.tsv',True,12)]:
    subset=[r for r in rows if r['name'].startswith('held-')==held]
    assert len(subset)==count
    with (here/file).open('w') as out:
        writer=csv.DictWriter(out,fieldnames=rows[0],delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(subset)
