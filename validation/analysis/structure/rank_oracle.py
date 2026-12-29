"""Check the spare-bit proposal on arbitrary mixed rule incidence graphs."""
from collections import Counter, defaultdict
import random
rng=random.Random(0x32351e04)
metrics=Counter()
for n in [1,2,3,15,16,17,31,32,33,63,64,65,127,128]:
    for _ in range(36):
        # Fact identity has a fixed threshold regardless of its sign in a rule.
        nf=rng.randint(4,2*n+4)
        threshold=[rng.choice([1,2,2,2,3,7]) for _ in range(nf)]
        initial=[0]*((n+15)//16)
        hits=[defaultdict(int) for _ in threshold]
        rules=[]
        for i in range(n):
            block=i//16
            base=(i%16)*4
            terms=rng.sample(range(nf),rng.randint(1,min(6,nf)))
            required=rng.randint(1,min(3,len(terms)))
            rules.append((terms[:required],terms[required:]))
            for j in range(required,3):initial[block]|=1<<(base+j)
            for j,f in enumerate(terms):
                lane=min(j,3) if j<required else 3
                hits[f][block]|=1<<(base+lane)
        temporary=[0]*len(initial)
        markers={}
        for f,blocks in enumerate(hits):
            if not blocks or threshold[f]!=2:continue
            b=max(blocks)
            stage=(blocks[b]<<1)&initial[b]
            assert temporary[b]&stage==0
            temporary[b]|=stage
            if stage:
                assert stage>>1 & blocks[b]==stage>>1
                markers[f]=(b,stage)
        metrics['markers']+=len(markers)
        metrics['graphs']+=1
        words=[0]*len(initial);touched=[]
        for row in range(5):
            for b in touched:words[b]=0
            touched.clear()
            assert not any(words)
            counts=Counter()
            for _ in range(rng.randrange(4*nf)):
                f=rng.randrange(nf)
                if not hits[f]:continue
                counts[f]+=1
                crossed=counts[f]==threshold[f]
                if f in markers:
                    b,stage=markers[f]
                    old=words[b]
                    if old&stage:
                        now=(old&(stage>>1))==0
                    else:
                        now=False
                        if old==0:touched.append(b)
                        words[b]|=stage
                    assert crossed==now
                    metrics['marked_hits']+=1
                if crossed:
                    for b,m in hits[f].items():
                        if not words[b]:touched.append(b)
                        words[b]|=m
                metrics['events']+=1
            got=set()
            assert len(touched)==len(set(touched))
            for b in touched:
                word=words[b]|initial[b]
                done=word&(word>>1)&(word>>2)&~(word>>3)&0x1111111111111111
                for j in range(16):
                    if done&(1<<(4*j)):got.add(b*16+j)
            expected={i for i,(pos,neg) in enumerate(rules) if
                      all(counts[f]>=threshold[f] for f in pos) and
                      all(counts[f]<threshold[f] for f in neg)}
            assert got==expected
            metrics['docs']+=1
print('PASS',dict(metrics))
