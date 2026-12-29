"""Static model of full normalized byte-DFA work, not an instrumented worker."""
import re
from pathlib import Path
from collections import Counter
here=Path(__file__).resolve().parents[1]
rare=here/'vocabulary/prepared/data/external'
common=here.parent/'eleventh/books/fixed/data/external'
fold=str.maketrans(dict(s.split('\t',1) for s in (here.parent/'main/columns12/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines()))
def model(body,keys):
    O=max(map(len,keys))-1
    n=len(body)
    r=Counter(docs=1,total=n)
    if O>63 or n<384 and (n<128 or O+1>n//12):return r
    assert n<=8192
    ends={}
    for w in keys:
        i=body.find(w)
        while i>=0:
            ends[i+len(w)]=max(i,ends.get(i+len(w),-1))
            i=body.find(w,i+1)
    r.update(admit=1,size=n,accept=len(ends),zero=int(not ends))
    for old in [True,False]:
        begin=0
        data=Counter()
        while begin<n:
            start=max(0,begin-O);limit=3404-(begin-start);left=n-begin
            take=left if old or left<=limit else min(limit,(left+O)//2)
            end=begin+take
            stride=max(0,end-start-O)//6;width=end-start-5*stride
            records=set()
            owned=0
            for lane in range(6):
                ls=start+lane*stride; skip=(begin-start if not lane else width-stride)
                hits=[e-ls-1 for e,i in ends.items() if ls<=i and e<=ls+width]
                records.update(hits)
                count=sum(h>=skip for h in hits)
                owned+=count
                if old and count>341:data['overflow']+=1
            data.update(owned=owned,trans=width*6,width=width,rec=len(records),simd=len(records)//16*6,tail=len(records)%16*6)
            begin=end
        assert data['owned']==len(ends)
        r.update({('old' if old else 'new')+k:v for k,v in data.items()})
    return r

print('panel width remappedSets fittedAsciiSets docs eligible zero bytes accept density oldTransitions oldOverflowLanes newTransitions occupiedSteps totalSteps oldPayload newPayload simdGroups scalarTailStates')
for path,tag in [(common,'books'),(rare,'vocab')]:
    for size in ('short','medium','long'):
        r=Counter()
        for f in sorted(path.glob(f'*-{size}-r*.rules')):
            raw=f.read_text().splitlines()
            terms={w.translate(fold) if i%2 else w for i,row in enumerate(raw)
                   for term in re.split('[&|~]',row) for w in (term.replace(r'\b',''),)}
            assert all(terms) and not any('{' in w for w in terms)
            remap=any(w.translate(fold)!=w for w in terms)
            keys={w.translate(fold).encode() for w in terms}
            assert len({w[0] for w in keys if w[0]<128})>=4
            fitted=all(re.search(b'[a-z]',w) for w in keys) and (len(keys)>64 or sum(map(len,keys))<=512)
            alpha={b for w in keys for b in w}
            nodes={w[:i] for w in keys for i in range(0,len(w)+1)}
            assert len(nodes)*4*(1<<len(alpha).bit_length())<=10<<20
            r.update(remap=int(remap),fitted=int(fitted))
            doc=f.with_suffix('.docs')
            assert doc.read_bytes()==(common/doc.name.replace('vocab-','books-')).read_bytes()
            for text in doc.read_text().split('\n')[:12]:
                r.update(model(text.translate(fold).encode(),keys))
        print(tag,size,r['remap'],r['fitted'],r['docs'],r['admit'],r['zero'],r['size'],r['accept'],'%.4f%%'%(100*r['accept']/max(1,r['size'])),r['oldtrans'],r['oldoverflow'],r['newtrans'],r['newrec'],r['newwidth'],8*r['accept'],26*r['newrec'],r['newsimd'],r['newtail'])
