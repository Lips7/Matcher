# Recompute new every-anchor test selection independently of actual backend.
import collections, math
for tri in [False, True]:
    words = [("key%08x"%((n*0x9e3779b9)&0xffffffff)).encode() for n in range(32)] + (["界".encode()] if tri else [])
    row=lambda b: ((int.from_bytes(b[:3],'little') * (0x9e3779b9<<8))&0xffffffff)>>19
    freq=collections.Counter()
    for w in words:
        for i in range(len(w)-3):
            freq[row(w[i:])]+=1
            freq[row(w[i+1:])]+=1
    chosen=collections.Counter()
    entries=[]
    for w in words:
        def key(i):return (freq[row(w[i:])] + freq[row(w[i+1:])])*(1+chosen[row(w[i:])])
        i=min(range(max(1,len(w)-3)),key=key)
        chosen[row(w[i:])]+=1
        entries.append(w[i:i+4])
    for rows,mul in [(16,-3),(16,1),(32,1),(64,13),(64,-2)]:
        masks = [[0]*rows for _ in range(6)]
        standard=mul!=-2
        reserved=tri or standard
        if reserved:
            for i in range(3,6):masks[i]=[1]*rows
        free=0
        for j,e in enumerate(entries):
            a,b,c,d=e.ljust(4,b'\0')
            hashes=[(x+y*mul)%rows for x,y in [(a,b),(b,c),(c,a),(c,d),(d,b),(d,a)]]
            if len(e)==3: bit=1
            elif standard: bit=1<<(1+j%7)
            else:
                if not free: free=255-reserved
                once=twice=0
                for mask,k in zip(masks,hashes):
                    twice|=once&mask[k]
                    once|=mask[k]
                best=twice&free or once&free or free
                bit=best&-best
                free^=bit
            for mask,k in zip(masks,hashes):mask[k]|=bit
        cols=5 if standard else 6
        score=sum(math.prod(sum(1 for x in mask if x&(1<<b)) for mask in masks[:cols]) for b in range(8))
        assert score < rows**cols//48
        def passes(x):
            a,b,c,d=x
            m=255
            for mask,(x,y) in zip(masks[:cols],[(a,b),(b,c),(c,a),(c,d),(d,b),(d,a)]):
                m&=mask[(x+y*mul)%rows]
            return m!=0
        bad=[]
        for j,w in enumerate(words):
            s=b'_'*64+w+b'_'*64
            for s in (s,s[:-64]):
                until=0
                for i in range(len(s)-3):
                    if passes(s[i:i+4]):
                        until=max(until,i)+12*max(chosen[row(s[i:])],1)
                        if until > i+24:
                            bad.append((j,i))
                            break
                        if i>=64 and s[i:i+len(entries[j])]==entries[j]:break
        print('tri',tri, 'rows',rows,'mult',mul,'score',score,'max',rows**cols//48,'failing word examples',bad[:5], 'count',len(bad))
