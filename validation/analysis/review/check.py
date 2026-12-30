"""Read-only abstract checks. No Matcher binary, regex parser, production corpora or timings."""
from collections import Counter
from itertools import product
from functools import lru_cache

PAD=255
def matrix(words, folded, endian):
    # Model physical fill order, including lookups hitting already-written labels.
    empty=(PAD,PAD)
    left=[empty]; right=[empty]; labels=[[0,0] for i in range(65536)]
    idx=lambda x,y: (x+y*256) if endian=='little' else (x*256+y)
    pair=lambda w: tuple(w[-2:].rjust(2,b'\xff'))
    for w in words:
        for j,q in enumerate([w[:-2],w]):
            if not q: continue
            v=(left,right)[j]
            if pair(q) not in v: v.append(pair(q))
            labels[idx(*pair(q))][j]=v.index(pair(q))
    for i in range(65536):
        p=i.to_bytes(2,endian)
        x,y=p.lower() if folded else p
        a,b=labels[idx(x,y)]
        u,v=labels[idx(PAD,y)]
        labels[i]=[a or u,b or v]
    # Reverse trie with defaults initialized from the covered terminal.
    table=[-1]*65536
    for i,w in sorted(enumerate(words),key=lambda p:(len(p[1]),-p[0])):
        ys=[n for n,t in enumerate(right) if bytes(t).endswith(w[-2:])]
        xs=[n for n,t in enumerate(left) if bytes(t).endswith(w[:-2][-2:])]
        for x,y in product(xs,ys):
            row=table
            at=256*x+y
            for b in w[:-4][::-1]:
                if type(row[at])==int:row[at]=[row[at]]*256
                row=row[at];at=b
            row[at]=i
    order=sorted(range(len(words)),key=lambda i:(-len(words[i]),i))
    chains={i:[k for k in order if words[i].endswith(words[k])] for i in order}
    result=Counter()
    def events(text,base=0):
        d=text.lower() if folded else text
        return sorted((end,end-len(w),i) for i,w in enumerate(words)
               for end in range(base+len(w),len(text)+1) if d.endswith(w,base,end))
    def scan(text):
        buf=text+b'\xff'*3
        prior=PAD; h=j=work=0; out=[]
        for pos in range(0,len(text),4):
            a,b,c,d=buf[pos:pos+4]
            x,y,z,v=(labels[idx(*p)] for p in [(prior,a),(a,b),(b,c),(c,d)])
            for end,(l,r) in enumerate([(h,x),(j,y),(x[0],z),(y[0],v)],pos+1):
                code=table[256*l+r[1]]
                off=end-4
                while type(code)==list:
                    assert end>=4 and end<=len(text)
                    octet=buf[off-1:off] if off else b'\xff'
                    code=code[(octet.lower() if folded else octet)[0]]
                    work+=1;off=max(0,off-1)
                if code>=0:
                    assert code==chains[code][0]
                    out.extend((end,end-len(words[i]),i) for i in chains[code])
            h,j,prior=z[0],v[0],d
            done=pos+4
            if work>64+done//4 and done<len(text):
                base=max(0,done-max(map(len,words))+1)
                result['mid_cut']+=int(text[done]&0xc0==0x80)
                result['mid_rewind']+=int(text[base]&0xc0==0x80)
                while text[base]&0xc0==0x80:base-=1
                tail=[e for e in events(text,base) if e[0]>done]
                result['crossing']+=sum(start<done for _,start,_ in tail)
                out.extend(tail);result['fallback']+=1
                break
        assert out==events(text), (text,out,events(text))
        result['texts']+=1;result['reports']+=len(out)
        return done if done<len(text) else None,work
    return scan,result

def check_matrix():
    # Include a three-byte suffix whose left class intersects the exact class
    # for a four-byte suffix. Include padding, case aliases, repeated literals.
    words=[s.encode() for s in ('a','ab','c','d','b','aab','aaab','baab','aaaab',
         'aaab','aab','猫','a猫','a猫','猫猫','猫猫猫','猫猫猫猫','猫猫猫猫猫','a猫猫猫猫',
         '🙂','🙂a猫','éa','Éa','a\0','\0','a[','a{','aaa','ba','猫a','🙂猫猫猫猫')]
    words += [b'a'*n for n in range(4,65)]
    for e,f in product(['little','big'],[False,True]):
        scan,count=matrix(words,f,e)
        for t in product(('a','A','b','\0','猫'), repeat=5):scan(''.join(t).encode())
        for i in range(8):
            for s in ['a'*92,'猫'*32,'a猫'*32,'🙂猫猫猫猫'*8,'a[a{aaAba猫\0éAÉa']:
                scan(('!'*i+s+'🙂a猫').encode())
        assert all(count[k] for k in ['fallback','crossing','mid_rewind','mid_cut'])
        print('matrix',e,f,dict(count))
    toy=[bytes([x,y,x,y]) for x,y in product(range(98,109),repeat=2)]+[b'a',b'b'+b'a'*63]
    scan,_=matrix(toy,True,'little')
    print('matrix control, first fallback and reverse steps',scan(b'a'*1024))


# Owners. Small direct abstract reduction over end-ordered verified events.
# r = raw AA, f = expansion member, c = multiple alternatives, g = guarded
# occurrence. A raw AA is always also a transformed aa.
def check_owners():
    R=[(9,'cf','',1),(8,'r','',2),(7,'f','r',1),(3,'g','',1),(1,'q','',2),(2,'xy','',1),(4,'v','g',1)]
    # Ignore scopes, assigning facts directly, allowing abstract affirmative
    # occurrences of a secondary both as positive and vetoes. A secondary
    # can be probed only if a single spelling has no guard.
    @lru_cache(None)
    def layout(rules):
        a={}
        for rid,pos,veto,n in rules:
            for p in pos:
                other=(pos+veto).replace(p,'')
                mode=('unknown' if p in a or other in ('c','g') else
                      'repeat' if n==2 else 'veto' if veto else 'need' if other else 'done')
                a[p]=(mode,other,rid)
        return a
    counts=Counter()
    for seq in product(('a','b','c','g','A','E','.'),repeat=5):
        s='' # source scalar E expands to aa
        origin=[];raw=''.join(seq)
        for i,ch in enumerate(seq):
            chars='aa' if ch=='E' else ch.lower()
            s+=chars; origin.extend([i]*len(chars))
        events=[]
        for j in range(1,len(s)+1):
            hits=[]
            for w,f in [('caa','c'),('aa','r'),('aa','q'),('ba','y'),('aa','v'),
                         ('a','f'),('b','x'),('g','g'),('c','c')]:
                if not s.endswith(w,0,j):continue
                a,b=origin[j-len(w)],origin[j-1]+1
                if f=='r' and raw[a:b]!='AA':continue
                if f=='g' and a and raw[a-1]!='.':continue
                hits.append((a,b,f))
            if hits:events.append((origin[max(0,j-3)],hits))
        for rules in (tuple(R),tuple(R[::-1]),tuple(R[1:]+[(5,'x','',1)])):
            # Compute canonical proof for each rule directly.
            evidence={f:[(a,b) for _,h in events for a,b,k in h if k==f] for f in 'cfrgqxyv'}
            truth=[]
            for rid,pos,veto,n in rules:
                if any(evidence[f] for f in veto) or any(len(evidence[f])<n for f in pos):continue
                a,b=min(min(evidence[f]) for f in pos)
                truth.append((a,max([b]+[evidence[f][n-1][1] for f in pos]),rid))
            actions=layout(rules)
            best=(99,99,99);limit=100;budget=4
            for t,(lower,hits) in enumerate(events):
                if best[0]<min(lower,limit) or limit<lower:break
                for a,b,f in hits:
                    if f not in actions or a>best[0]:continue
                    mode,other,rid=actions[f]
                    if mode=='unknown':
                        limit=min(limit,a);continue
                    if (a,b,rid)>=best:continue
                    if mode!='done':
                        if budget==0:
                            counts['exhausted']+=1;limit=min(limit,a);continue
                        budget-=1
                        later=events[t+1:] if mode=='repeat' else events
                        k=next((y for _,h in later for x,y,z in h if z==(other or f)),None)
                        if (mode=='veto')!=(k is None):continue
                        b=max(k or 0,b)
                    best=min(best,(a,b,rid))
            counts['cases']+=1
            if best[0]<limit:
                assert best==min(truth,default=(99,99,99)),(seq,rules,best,truth)
                counts['positive' if truth else 'negative']+=1
            else:counts['replay']+=1
    print('owners',dict(counts))

if __name__=='__main__':
    check_matrix()
    check_owners()
