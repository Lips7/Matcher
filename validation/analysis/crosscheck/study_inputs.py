"""Optional local static pass. Writes no dictionary terms or document text."""
import csv
from collections import Counter
from hashlib import sha256
from pathlib import Path
import re,sys
from contact import Contact

here = Path(__file__).resolve().parent
root = Path(sys.argv[1]) if len(sys.argv)>1 else here.parents[1]
repo = Path(sys.argv[2]) if len(sys.argv)>2 else root.parents[1]/'Matcher'
data = root/'sixteenth/crossed/data/external'
more = root/'fourteenth/more-prose/data/external'
mapping = (repo/'matcher_rs/process_map/NORMALIZE.txt').read_bytes()
assert sha256(mapping).hexdigest()=='213d1eb579b7b88cdd1ddf6eb20234c66d3a958b58e8c07bfc799ab85dae3ca3'
norm = dict(x.split('\t',1) for x in mapping.decode().splitlines())
fold = str.maketrans(norm)
lower = str.maketrans('ABCDEFGHIJKLMNOPQRSTUVWXYZ','abcdefghijklmnopqrstuvwxyz')
assert all(v and v==v.translate(fold) for v in norm.values())
assert all(chr(i).translate(fold)==chr(i).translate(lower) for i in range(128))
def alpha(x):
    return x.isalnum() or x=='_'
def hit(s,w,guard,transformed=False):
    i=s.find(w)
    while i>=0:
        if not guard: return i+len(w)
        j=i+len(w)
        left=s[i-1] if i else ' '
        right=s[j] if j<len(s) else ' '
        if transformed:
            left=norm.get(left,left)[-1]
            right=norm.get(right,right)[0]
        if not (alpha(left) or alpha(right)): return j
        i=s.find(w,i+1)
    return 0
def measure(path):
    rules=path.read_text().splitlines()
    texts=path.with_suffix('.docs').read_text().splitlines()
    parsed=[]
    vocab=Counter()
    for i,r in enumerate(rules):
        a,op,b=re.split('([&|~])',r)
        g=a.startswith(r'\b')
        if g:
            assert a.endswith(r'\b')
            a=a[2:-2]
        assert a.isalpha() and b.isalpha() and a!=b
        normed=i%2
        if normed:
            assert a==a.translate(fold) and b==b.translate(fold)
        vocab.update([a,b])
        parsed.append((normed,a,op,b,g))
    assert len(parsed)==len(rules)
    assert all(any(i==j and g for i,a,o,b,g in parsed) for j in [0,1])
    assert all(any(i==j and o=='~' for i,a,o,b,g in parsed) for j in [0,1])
    assert max(vocab.values())<8 and max(len(w.encode()) for w in vocab)<=64
    keys=[w.translate(fold) for w in vocab]
    remap=any(w!=k for w,k in zip(vocab,keys))
    assert max(Counter(keys).values())<8
    fold_ok=(len(keys)>=4 and len({k[0] for k in keys if k[0].isascii()})>=4
             and (len(keys)>64 or sum(len(k.encode()) for k in keys)<=512)
             and all(re.search('[a-z]',k) and not re.search('[A-Z]',k) for k in keys))
    contact=Contact(keys,fold)
    result=Counter()
    sizes=[len(t.encode()) for t in texts]
    for text,n in zip(texts,sizes):
        s=text.translate(lower)
        full=text.translate(fold)
        edited=s!=full
        result['dirty']+=edited
        # The complete model includes veto rules. Only unvetoed rules can
        # certify the initial source probe. Ordered completion is optimistic.
        final=set()
        candidates=[]
        for i,(normed,a,op,b,g) in enumerate(parsed):
            view=full if normed else text
            l=hit(view,a,g)
            r=hit(view,b,False)
            if (l and r if op=='&' else l or r if op=='|' else l and not r):
                final.add(i)
            if op=='~':continue
            if normed:
                l=hit(s,a,g,True)
                r=hit(s,b,False)
            else:
                if a.translate(fold)!=a.translate(lower):l=0
                if b.translate(fold)!=b.translate(lower):r=0
            if l and r or (op=='|' and (l or r)):
                assert i in final
                candidates.append(max(l,r) if op=='&' else min(v for v in (l,r) if v))
        result['winning_docs']+=bool(final)
        result['wins']+=len(final)
        if not fold_ok or n>(128 if remap else 512): continue
        result['eligible']+=1
        result['eligible_B']+=n
        result['early']+=bool(candidates)
        result['early_B']+=len(text[:min(candidates)].encode()) if candidates else n
        if not candidates and edited:
            contact.add(text)
            result['restart']+=1
            result['restart_B']+=n
    assert result['restart']==contact.counts['contacts_checked']
    return dict(name=path.stem,**contact.counts,docs=len(texts),min_B=min(sizes),max_B=max(sizes),
                keys=len(keys),remap=int(remap),fold_ok=int(fold_ok),
                **{k:result[k] for k in 'dirty winning_docs wins eligible early restart eligible_B early_B restart_B'.split()},
                docs_sha256=sha256(path.with_suffix('.docs').read_bytes()).hexdigest(),
                rules_sha256=sha256(path.read_bytes()).hexdigest())
rows=[]
for p in sorted(more.glob('more-*.rules')):
    if '-long-' not in p.name: rows.append(measure(p))
with (root/'sixteenth/crossed/pair-audit.tsv').open() as stream:
    for r in csv.DictReader(stream,delimiter='\t'):
        for op in ('Compound','Single'):
            name=r['pair']+op+'128'
            q=measure(data/(name+'.rules'))
            kind=op.lower()
            assert q['docs_sha256']==r['docs_sha256'] and q['rules_sha256']==r[kind+'_rules_sha256']
            assert q['wins']==int(r[kind+'_hits']) and q['winning_docs']==int(r[kind+'_matching_docs'])
            old=next(x for x in rows if x['name']=='more-'+r['pair'][1:]+'-r128')
            assert q['docs_sha256']==old['docs_sha256'] and old['rules_sha256']==r['compound_rules_sha256']
            assert q['remap']==1
            if op=='Single':
                expected=(more/(old['name']+'.rules')).read_bytes().replace(b'&',b'|')
                assert expected==(data/(name+'.rules')).read_bytes()
            rows.append(q)
assert len(rows)==60
with (here/'inputs.tsv').open('w') as out:
    writer=csv.DictWriter(out,fieldnames=rows[0],delimiter='\t',lineterminator='\n')
    writer.writeheader()
    writer.writerows(rows)
