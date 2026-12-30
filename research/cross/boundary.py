"""Check prefix certificates against exact substring matches on short UTF-8 sources."""
from itertools import product
from collections import Counter
from count import fold,keys,win
vocabularies=[
    ['a','Ａ','ab','abc','b','ß','ss','s','i','\u0307','f','ffi','i̇b','sbc','z'],
    ['a','b','c','s','Ａ','ß','i','\u0307','i̇'],
    ['ff','aß','i̇','ss','ssb','ß','Ｚ','abc','ab','sｂ','aa','ＡＡ','\u0307'],
    ['zzz','猫','彡','看','💫','猫s','💫a'],
]
def words(book):
    n=len(book)
    return [(fold(w),2*(n-i)+1) for i,w in enumerate(book)]
def exact(src):
    view=b''
    lo=[];hi=[];bounds=[0];width={0:0}
    for ch in src:
        pos=bounds[-1]
        end=pos+len(ch.encode())
        bounds.append(end)
        out=fold(ch)
        view+=out
        lo.extend([pos]*len(out));hi.extend([end]*len(out))
        width[end]=len(view)
    return view,lo,hi,bounds,width
def check():
    counts=Counter()
    for length in range(5):
        for chars in product('abＡßİﬃ猫',repeat=length):
            src=''.join(chars)
            s=src.encode()
            view,lo,hi,bounds,width=exact(src)
            counts['sources']+=1
            for book in vocabularies:
                ts=words(book)
                M=max(len(w) for w,id_ in ts)
                def best(end):
                    result=None
                    for w,id_ in ts:
                        start=view.find(w,0,width[end])
                        if start>=0:result=win(result,(lo[start],hi[start+len(w)-1],id_))
                    return result
                firsts={cut:best(cut) for cut in bounds}
                n=firsts[len(s)]
                counts['dictionaries_x_sources']+=1
                for cut in bounds:
                    hit=firsts[cut]
                    if hit and (hit[0]==0 or width[cut]>=M and lo[width[cut]-M]>=hit[0]):
                        assert hit==n
                        counts['settled_without_raw']+=1
                for i,start in enumerate(bounds[:-1]):
                    for end in bounds[i+1:]:
                        for rid in [0,100]:
                            r=(start,end,rid)
                            want=win(n,r)
                            raw_cap=end if not start else start+4*M
                            if start and s[start:start+M].isascii():raw_cap=start+M
                            cut=max(k for k in bounds if k<=raw_cap)
                            assert win(r,firsts[cut])==want
                            counts['hypothetical_raw_candidates']+=1
                            if n:
                                L=end-start
                                p=bounds[bounds.index(n[0])-1] if n[0] else None
                                B=max(min(n[1],n[0]+L),p+L if p is not None else 0)
                                assert r>=n or end<=B
                                counts['reverse_bounds']+=1
                            k=min(k for k in bounds if k>=min(len(s),max(end,start+M)))
                            b=win(r,firsts[k])
                            if b[1]<=k and (b[0]==0 or width[k]>=M and lo[width[k]-M]>=b[0]):
                                assert b==want
                                counts['settled_with_raw']+=1
    print('map_keys',len(keys))
    print('nonempty',sum(bool(val) for val in keys.values()))
    print('unstable_outputs',sum(fold(val)!=val.encode() for val in keys.values()))
    for k,v in counts.items():print(k,v)
if __name__=='__main__':check()
