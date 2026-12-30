"""Count windows offered to normalization with fixed find contracts. No elapsed time."""
from pathlib import Path
from collections import Counter
from bisect import bisect_left, bisect_right
import csv, re
ROOT=Path(__file__).resolve().parent.parents[1]
BASE=ROOT/'twentysixth/draft'
SCOPE=ROOT/'twentyfifth/scope'
D=SCOPE/'prepared/data/external'
def rows(f):
    return csv.reader(f.open(),delimiter='\t')
keys=dict(line.split('\t',1) for line in (BASE/'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if line)
assert all(len(ch)==1 and out for ch,out in keys.items())
def fold(s):return ''.join(keys.get(ch,ch) for ch in s).encode()
assert all(fold(chr(c))==chr(c).lower().encode() for c in range(128))
table={name:tuple(map(int,fields)) for name,variant,*fields in list(rows(SCOPE/'oracle.tsv'))[1:]}
def stats(words,s,ns,lo,hi):
    hits=[]
    for i,w in words:
        pos=s.find(w)
        if pos>=0:hits.append((pos,pos+len(w),i))
    nhits=[]
    for i,w in ns:
        pos=view.find(w)
        if pos>=0:nhits.append((lo[pos],hi[pos+len(w)-1],i))
    return min(hits,default=None),min(nhits,default=None),len(hits)+len(nhits)
def win(a,b):
    return b if a is None else a if b is None else min(a,b)
def check(stats):
    print(' '.join(stats))
def report(counts):
    for key,c in counts.items():
        print(*key,*c.values(),sep='\t')
def batch():
    counts={}
    details=[]
    for shape in ['normalize','mixed']:
        for family,name,lang,band,scale,nd,nw,bytes_ in rows(SCOPE/'prepared/cross.tsv'):
            label=name+'-'+shape
            words=(D/f'{label}.rules').read_text().splitlines()
            srcs=(D/f'{label}.docs').read_text().splitlines()
            raw=[(i,w.encode()) for i,w in enumerate(words) if shape=='mixed' and i%2==0]
            ns=[(i,fold(w)) for i,w in enumerate(words) if shape!='mixed' or i%2==1]
            assert all(w for i,w in ns)
            o=[0]*6
            for row,src in enumerate(srcs):
                global view
                s=src.encode()
                view=fold(src)
                out=[0]
                starts=[0]
                lo=[];hi=[]
                for char in src:
                    end=starts[-1]+len(char.encode())
                    width=len(keys.get(char,char).encode())
                    lo.extend([starts[-1]]*width);hi.extend([end]*width)
                    out.append(out[-1]+width);starts.append(end)
                def floor(v):return starts[bisect_right(starts,v)-1]
                def ceil(v):return starts[min(len(starts)-1,bisect_left(starts,v))]
                def at(v):return out[bisect_left(starts,v)]
                r,n,c=stats(raw,s,ns,lo,hi)
                ans=win(r,n)
                o[0]+=1;o[1]+=int(ans is not None);o[2]+=c;o[3]+=ans[0] if ans else 0
                o[4]+=len(s)!=len(view);o[5]+=s!=view
                N=len(s)
                words_n={w for i,w in ns if not (shape=='mixed' and s.isascii()) or w.isascii()}
                words_r={w for i,w in raw if not (shape=='mixed' and s.isascii()) or w.isascii()}
                M=max(map(len,words_n),default=0)
                L=max(map(len,words_r),default=0)
                stream=all(w.isascii() for w in words_n)
                # All-ASCII vocabularies fit the dense DFA budget. Small Shift
                # plans use the same non-ASCII streaming condition for find.
                if stream:
                    assert (1+sum(map(len,words_n)))*256*4<10*1024**2
                none=not words_n or (shape=='mixed' and N<=64 and s==view)
                assert N<16384
                old=N if not r else r[1] if r[0]==0 else floor(r[0]+4*M)
                capped=old
                if r and r[0]!=0 and M:
                    lim=min(N,r[0]+M)
                    if s[r[0]:lim].isascii():
                        capped=min(old,lim)
                        assert n is None or n>=r or n[1]<=capped
                c=Counter(rows=1,src=N,has_raw=int(bool(r)),has_norm=int(bool(n)),
                          raw_wins=int(r is not None and ans==r),norm_wins=int(n is not None and ans==n),
                          raw_zero=int(bool(r and r[0]==0)),either_zero=int(bool(ans and ans[0]==0)),
                          nohit=int(ans is None),same_start=int(bool(r and n and r[0]==n[0])),
                          ties=int(bool(r and n and r[:2]==n[:2])),merged_or_pruned=int(none),
                          stream=int(not none and stream and not s[:old].isascii()))
                if not none:
                    # The first normalized match found on the prefix may
                    # differ from its full-view winner. Compute it on demand.
                    def settle(k):
                        plen=at(k)
                        if n is None or n[1]<=k:
                            hit=n
                        else:
                            hit=None
                            for i,w in ns:
                                pos=view.find(w,0,plen)
                                if pos>=0:hit=win(hit,(lo[pos],hi[pos+len(w)-1],i))
                        b=win(r,hit)
                        ok=(b is not None and b[1]<=k and
                            (b[0]==0 or (plen>=M and lo[plen-M]>=b[0])))
                        if ok:assert ans==b,(label,row,src,r,n,b,M,k)
                        return ok
                    def budget(limit,mode):
                        if stream and not s[:limit].isascii():
                            return 0,0,0
                        k=0
                        if mode=='base' or mode=='cap':
                            if limit>=4096 and not stream and not s[:limit].isascii():k=floor(64)
                        if mode.startswith('probe'):
                            p=int(mode[5:])
                            if limit>=2*p and not stream:k=floor(p)
                        if mode=='adaptive' and not stream:
                            if r:k=min(limit,ceil(min(64,max(r[1],r[0]+M))))
                            elif limit>=128:k=floor(64)
                        if k and k<limit:
                            if settle(k):return k,1,0
                            return limit+k,0,k
                        return limit,0,0
                    for mode in ('base','cap','probe32','probe64','probe128','adaptive'):
                        # Probe-only variants start from the current cap.
                        size,done,redo=budget(capped if mode=='cap' else old,mode)
                        c[mode+'_B']+=size;c[mode+'_settled']+=done;c[mode+'_redo_B']+=redo
                    c['base_limit_B']+=old
                    c['ascii_limit_B']+=capped
                    if r and n:c['raw_earlier_or_equal']+=int(r<=n)
                    if r:
                        c['raw_first512']+=int(r[1]<=512)
                        c['raw_first64']+=int(r[1]<=64)
                        c['raw_first16']+=int(r[1]<=16)
                    if n:
                        c['norm_first512']+=int(n[1]<=512)
                        c['norm_first64']+=int(n[1]<=64)
                        c['norm_first16']+=int(n[1]<=16)
                    if n and L:
                        # A stronger upper bound if raw is searched second.
                        # Any earlier start is at most prev(n.start), any tie
                        # must end by n.end or length L.
                        alt=min(N,max(min(n[1],n[0]+L),floor(n[0]-1)+L if n[0] else 0))
                        assert not r or r>=n or r[1]<=alt
                        c['reverse_raw_limit_B']+=floor(alt)
                    elif L:c['reverse_raw_limit_B']+=N
                    if L:c['raw_limit_B']+=N
                for group in ['all',band,family]:
                    counts.setdefault((shape,group),Counter()).update(c)
                details.append((shape,name,row,c))
            assert tuple(o)==table[label],(label,o,table[label])
    names=list(dict.fromkeys(k for v in counts.values() for k in v))
    for file,tab,labels in [('summary.tsv',[(x,y,c) for (x,y),c in counts.items()],('shape','bucket')),
                            ('detail.tsv',details,('shape','unit','row'))]:
        with open(file,'w') as f:
            print(*labels,*names,sep='\t',file=f)
            for *key,c in tab:print(*key,*[c[k] for k in names],sep='\t',file=f)
if __name__=='__main__':batch()
