"""Offline model of compiling the first spelling of every accepting state as an event.
Uses unmodified archive inputs and the round-14 grammar reader. No new timings."""
from pathlib import Path
import csv,sys,re
from collections import defaultdict, Counter, deque
HERE=Path(__file__).resolve().parent
O=HERE.parents[1]
S=O.parent
sys.path.insert(0,str(O/'fourteenth/pipeline'))
from census import parse, approve, fold, norm, word
from exposure import samples
families={'case':'continuum/unstable/novel','langs':'continuum/unstable/language',
       'natural':'rethink/mine/compounds','rules':'horizon/scope-log/ordinary',
       'west':'flow/data','confirm':'flow/confirm-log/work/data','hold':'horizon/hold/data',
       'software':'ongoing/tenth/held/data','books':'ongoing/eleventh/books/fixed/data',
       'vocab':'ongoing/twelfth/vocabulary/prepared/data'}

def pack(f,raw,n,g):
    # Staged workload stores a two-bit guard request rather than Rust's four-bit
    # boundary truth table. Map each request to the corresponding guard set.
    guard=sum(1<<i for i in range(4) if i&g==g)
    assert 0<=f<65536 and 1<=n<=2047 and guard
    return (f | (n<<16) | (guard<<27) | (int(raw)<<31))

def unpack(a):
    return a&65535,bool(a>>31),(a>>16)&2047, (a>>27)&15

def corpus():
    for family,sub in families.items():
        root=S/sub/'external'
        for row in (root/'index.tsv').read_text().splitlines():
            name,kind,nd,nw=row.split('\t')
            if kind!='mixed':continue
            if family=='software':width='all';band=name.split('-')[-1]
            elif family in ('books','vocab'):width,band=name.split('-')[-2:]
            else:_,width,band=name.split('-',2)
            lines=(root/(name+'.rules')).read_text().splitlines()
            docs=(root/(name+'.docs')).read_text().splitlines()
            assert len(lines)==int(nw) and len(docs)==int(nd)
            groups,facts,rules=parse(lines)
            keys=[k.encode() for k,rows in groups.items() for _ in rows]
            folded=(len(keys)>=4 and all(re.search(b'[a-z]',k) and not re.search(b'[A-Z]',k) for k in keys)
                    and (len(keys)>64 or sum(map(len,keys))<=512)
                    and len({k[0] for k in keys if k[:1].isascii()})>=4)
            yield family,name,width,band,docs,groups,facts,folded

class Machine:
    def __init__(self,groups):
        entries=sorted((k.encode(),w,rs) for k,d in groups.items() for w,rs in d.items())
        self.entries=entries
        self.keys=[k for k,w,r in entries]
        self.maxlen=max(map(len,self.keys))
        self.remap=any(k!=w.encode() for k,w,r in entries)
        self.counted=any(n!=1 for k,w,r in entries for _,_,n,_ in r)
        self.alpha=len(set(b''.join(self.keys)))+1
        edges=[{}]; ends=[[]]
        for i,(k,w,r) in enumerate(entries):
            node=0
            for b in k:
                if b not in edges[node]:
                    edges[node][b]=len(edges)
                    edges.append({});ends.append([])
                node=edges[node][b]
            ends[node].append(i)
        queue=deque(edges[0].values());fail=[0]*len(edges)
        headidx={};heads=[];links=[None]*len(entries)
        while queue:
            u=queue.popleft()
            ends[u]+=ends[fail[u]]
            if ends[u]:
                headidx[u]=len(heads);heads.append(ends[u][0])
                for j,i in enumerate(ends[u]):
                    after=ends[u][j+1] if j+1<len(ends[u]) else -1
                    assert links[i] in (None,after)
                    links[i]=after
            for x,v in edges[u].items():
                f=fail[u]
                while f and x not in edges[f]:f=fail[f]
                fail[v]=edges[f].get(x,0)
                queue.append(v)
        assert None not in links
        # A single vector: pattern-indexed prefix plus first outputs indexed by state.
        table=[]
        for i in list(range(len(entries)))+heads:
            k,w,rs=entries[i]
            a,b=0,0
            if len(rs)<=2:
                a=pack(*rs[0])
                if len(rs)==2:b=pack(*rs[1])
            table.append((i,len(k),a,b,links[i]))
            for p,t in zip((a,b),rs):
                f,raw,n,g=t
                if p:
                    uf,ur,un,ug=unpack(p)
                    assert (uf,ur,un)==(f,raw,n)
                    assert all(bool(ug&(1<<j))==(j&g==g) for j in range(4))
        for u,idx in headidx.items():
            prog=[];at=len(entries)+idx
            while at!=-1:
                i,n,a,b,at=table[at]
                assert n==len(entries[i][0])
                prog.append(i)
            assert prog==ends[u]
        self.edges=edges;self.ends=ends;self.fail=fail;self.table=table
        self.heads=heads;self.headidx=headidx
        self.quads=folded_limit(self)

def folded_limit(m):
    # Initial width gate only. In this model it identifies 42 ordinary
    # folded long-key cells previously reconstructed in paths.py.
    return not m.remap and min(map(len,m.keys))>=4 and len(m.keys)<=512 and m.maxlen<=64

def counts(m,docs,folded):
    E=m.entries
    c=Counter(sets=1,states=len(m.edges),heads=len(m.heads),spellings=len(E),
              distinct_heads=len(set(m.heads)),duo=sum(len(rs)==2 for _,_,rs in E),
              wide=sum(len(rs)>2 for _,_,rs in E),budget=16*len(m.table),
              edge_bytes=len(m.edges)*m.alpha*4)
    edges=m.edges; ends=m.ends; fail=m.fail
    for text in docs:
        normed=text.translate(fold)
        data=normed.encode()
        rawbytes=len(text.encode())
        retire=rawbytes>=4096 or (rawbytes>=384 and m.counted and (not folded or not m.quads))
        at=[];cum=[0]
        for i,ch in enumerate(text):
            flat=norm.get(ch,ch)
            for y in flat:
                at.extend([(i,len(cum)-1)]*len(y.encode()))
                cum.append(cum[-1]+len(y.encode()))
        assert len(at)==len(data)
        c['docs']+=1;c['bytes']+=len(data)
        if folded and m.quads and (len(data)<4096 or len(m.keys)<=128):
            c['quads']+=1
        if len(data)<384 and (len(data)<128 or m.maxlen>len(data)//12):c['serial']+=1
        node=0
        distinct=set()
        previous=set()
        accepted=0
        done=set()
        seen=Counter()
        for off,b in enumerate(data):
            while node and b not in edges[node]:node=fail[node]
            node=edges[node].get(b,0)
            out=ends[node]
            if not out:continue
            accepted+=1
            c['heads_seen']+=1
            previous.add(('head',m.headidx[node]))
            distinct.add(len(E)+m.headidx[node])
            c['multi_head']+=len(out)>1
            c['full_chain']+=all(i in done for i in out)
            c['only_first']+=len(out)==1 and len(E[out[0]][2])==1
            for j,i in enumerate(out):
                key,rawterm,rs=E[i]
                c['reports']+=1
                previous.add(('pattern',i))
                if j:distinct.add(i)
                if i in done:
                    c['retired']+=1
                    continue
                previous.add(('target',i))
                if len(rs)>=2:previous.add(('many',i))
                c['live']+=1
                c['live1' if len(rs)==1 else 'live2' if len(rs)==2 else 'live_more']+=1
                c['targets']+=len(rs)
                c['alias']+=rawterm.encode()!=key
                c['all_raw']+=all(r for f,r,n,g in rs)
                c['free']+=all(not r and n==1 and not g for f,r,n,g in rs)
                c['all_nog']+=all(n==1 and not g for f,r,n,g in rs)
                c['guard']+=any(g for f,r,n,g in rs)
                c['counted']+=any(n>1 for f,r,n,g in rs)
                pos=off+1-len(key)
                a,left=at[pos]
                d,right=at[off]
                d+=1;right+=1
                assert cum[left]==pos and cum[right]==off+1
                complete=retire
                for f,r,n,g in rs:
                    if r and text[a:d]!=rawterm:
                        complete=False;c['bad_raw']+=1
                        continue
                    if g and not (approve(text,a,d,g) if r else approve(normed,left,right,g)):
                        complete=False;c['bad_guard']+=1
                        continue
                    c['delivered']+=1
                    if n>1:
                        seen[f]+=1
                        if seen[f]!=n:complete=False
                if complete:done.add(i)
        c['old_distinct']+=len(previous)
        c['new_distinct']+=len(distinct)
        c['null']+=accepted==0
        c['sparse']+=accepted*32<len(data)
        c['dense']+=accepted*8>=len(data)
    # Count logical objects addressed (one per vector element and one per extra slice),
    # not machine loads or cache-line misses. Exclude unchanged scope/guard/bitmap/slot work.
    c['old']=c['heads_seen']+c['reports']+c['live']+c['live2']+c['live_more']
    c['new']=c['reports']+2*c['live_more']
    assert c['live']+c['retired']==c['reports']
    assert c['live1']+c['live2']+c['live_more']==c['live']
    return c

def main():
    cache={}
    details=[]
    for fam,name,width,band,docs,groups,facts,folded in corpus():
        k=(fam,re.sub('-(short|long|medium)-','-',name)) if fam!='software' else (fam,name)
        if k not in cache:cache[k]=(groups,Machine(groups))
        alt,m=cache[k]
        assert alt==groups,(fam,name)
        c=counts(m,docs,folded)
        if fam=='case' and folded:tag='folded_case'
        elif fam in ('rules','west','hold','confirm') and folded:tag='folded_long'
        elif fam in ('case','langs','natural'):tag='nonfolded'
        else:tag=fam
        details.append((name,fam,width,tag,c))
    emit(details)

def emit(details):
    grouped=defaultdict(Counter)
    for name,fam,width,tag,c in details:
        assert width in ('short','medium','long','all')
        grouped[tag,width]+=c
        if tag=='folded_case':grouped[name.split('-',2)[-1],width]+=c
    for width in ('short','medium','long'):
        assert grouped['folded_long',width]['sets']==42
        assert grouped['folded_case',width]['sets']==27
        assert grouped['nonfolded',width]['sets']==60
    columns=['sets','budget','edge_bytes','spellings','heads','distinct_heads','wide','docs','quads','serial','null','sparse','dense','bytes','heads_seen','multi_head','reports','retired','live','live1','live2','live_more','targets','free','old','new','old_distinct','new_distinct']
    print('group width',*columns)
    for key,v in sorted(grouped.items()):print(*key,*(v[k] for k in columns))
    fields=sorted({k for *_,c in details for k in c})
    with (HERE/'plan.tsv').open('w') as fp:
        print('name','family','width','group',*fields,sep='\t',file=fp)
        for *ids,v in details:print(*ids,*(v[k] for k in fields),sep='\t',file=fp)
    assert grouped['folded_case','medium']['heads_seen']==131352
    assert grouped['folded_case','long']['heads_seen']==377021

if __name__=='__main__':main()
