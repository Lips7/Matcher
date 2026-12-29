"""Independent generated check of the masked-position collector and block-head permutation."""
from collections import Counter,defaultdict
from random import Random
rng=Random(0x32351e04)
stats=Counter()
posbits=0x7777777777777777
ranges={}
words=[]
touched=[]

def run(n):
    fcount=rng.randint(4,2*n+4)
    rank=[rng.choice((1,1,1,2,3,7)) for _ in range(fcount)]
    initial=[0]*((n+15)//16)
    raw=[defaultdict(int) for _ in rank]
    uses=[False]*fcount
    rules=[]
    for i in range(n):
        block=i//16
        base=(i%16)*4
        terms=rng.sample(range(fcount),rng.randint(1,min(6,fcount)))
        required=rng.randint(1,min(3,len(terms)))
        rules.append((terms[:required],terms[required:]))
        for j in range(required,3):initial[block]|=1<<(base+j)
        for j,f in enumerate(terms):
            lane=j if j<required else 3
            raw[f][block]|=1<<(base+lane)
            uses[f]|=j<required
    postings=[]
    for f,row in enumerate(raw):
        chain=list(reversed(row.items()))
        if chain and not chain[0][1]&posbits:
            for i,(b,h) in enumerate(chain):
                if h&posbits:
                    stats['swapped']+=1
                    chain[0],chain[i]=chain[i],chain[0]
                    break
        assert bool(chain and chain[0][1]&posbits)==uses[f]
        postings.append(chain)
    stats['graphs']+=1
    words.extend([0]*max(0,len(initial)-len(words)))
    for doc in range(5):
        for b in touched:words[b]=0
        touched.clear()
        assert not any(words)
        counts=Counter()
        hits=defaultdict(list)
        # Nondecreasing source ends for ranked conditions. Independent
        # starts can deliver unordered end pairs for uncounted facts.
        events=[]
        for _ in range(rng.randint(0,3*fcount)):
            f=rng.randrange(fcount)
            if not postings[f]:continue
            end=rng.randint(1,20)
            start=rng.randrange(end)
            events.append((end if rank[f]>1 else rng.randint(1,20),f,start,end))
        for order,f,start,end in sorted(events):
            hits[f].append((start,end))
            hblock,hbits=postings[f][0]
            required=hbits&posbits
            if rank[f]==1:
                first=crossed=not(words[hblock]&required)
            else:
                counts[f]=min(counts[f]+1,rank[f])
                first=counts[f]==1
                crossed=len(hits[f])==rank[f]
            if crossed:
                for b,m in postings[f]:
                    if not words[b]:touched.append(b)
                    words[b]|=m
            if required:
                if first:
                    ranges[f]=((start,end),end)
                else:
                    old,completion=ranges[f]
                    if rank[f]==1:completion=min(completion,end)
                    elif crossed:completion=end
                    ranges[f]=(min(old,(start,end)),completion)
            stats['events']+=1
        got={}
        for b in touched:
            word=words[b]|initial[b]
            winners=word&(word>>1)&(word>>2)&~(word>>3)&0x1111111111111111
            for j in range(16):
                if winners&(1<<(4*j)):
                    idx=b*16+j
                    positive=rules[idx][0]
                    s,t=min(ranges[f][0] for f in positive)
                    got[idx]=(s,max(t,max(ranges[f][1] for f in positive)))
        expected={}
        for i,(p,v) in enumerate(rules):
            if any(len(hits[f])<rank[f] for f in p) or any(len(hits[f])>=rank[f] for f in v):continue
            anchors=[];ends=[]
            for f in p:
                s,e=min(hits[f])
                nth=sorted(end for _,end in hits[f])[rank[f]-1]
                anchors.append((s,max(e,nth)))
                ends.append(nth)
            s,e=min(anchors)
            expected[i]=(s,max(e,max(ends)))
        assert got==expected
        stats['rows']+=1;stats['winners']+=len(got)
for _ in range(28):
    for n in [129,17,65,1,2,3,15,16,31,32,33,63,64,127,128]:
        run(n)
print('PASS',dict(stats))
