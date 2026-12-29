"""Offline static comparison model of byte-DFA column acceptance for ordinary full scans."""
from pathlib import Path
from collections import Counter,defaultdict,deque
from argparse import ArgumentParser
import re
p=ArgumentParser(description=__doc__)
p.add_argument('--repo',type=Path,default=Path(__file__).resolve().parent/'trial')
p.add_argument('--scratch',type=Path,default=Path('/workspace/scratch'))
opts=p.parse_args()
norm=dict(x.split('\t') for x in (opts.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
fold=str.maketrans(norm)
paths={'case':'continuum/unstable/novel','rules':'horizon/scope-log/ordinary','fresh':'flow/data',
       'confirm':'flow/confirm-log/work/data','hold':'horizon/hold/data'}
def automaton(words):
    # The lane collector cares only whether one output is possible at
    # this byte. Distinct aliases and inherited suffixes share a state.
    edges=[{}]; accept=[False]
    for w in words:
        u=0
        for x in w:
            if x not in edges[u]:
                edges[u][x]=len(edges);edges.append({});accept.append(False)
            u=edges[u][x]
        accept[u]=True
    queue=deque(edges[0].values());fail=[0]*len(edges)
    while queue:
        u=queue.popleft()
        accept[u]|=accept[fail[u]]
        for x,v in edges[u].items():
            f=fail[u]
            while f and x not in edges[f]: f=fail[f]
            fail[v]=edges[f].get(x,0)
            queue.append(v)
    def hits(data):
        u=0
        for i,x in enumerate(data):
            while u and x not in edges[u]: u=fail[u]
            u=edges[u].get(x,0)
            if accept[u]: yield i
    return hits
def simulate(raw,overlap,hits):
    data=raw.translate(fold).encode()
    l=len(data)
    t=Counter(docs=1,allBytes=l)
    if l<384 and (l<128 or overlap+1>l//12): return t
    # This model is for these particular case and long sparse-control documents.
    assert 64<=l<=8192
    t['blocks']=1;t['bytes']=l
    stride=(l-overlap)//6
    w=l-5*stride
    warm=w-stride
    masks=[0]*w
    for lane in range(6):
        for step in hits(data[lane*stride:lane*stride+w]):
            masks[step]|=1<<lane
    t['steps']=w
    old=[[] for _ in range(6)]
    new=[[] for _ in range(6)]
    for step,mask in enumerate(masks):
        # Baseline profile-on-ends10 short-circuits if any lane accepts.
        t['oldOuter']+=(mask & -mask).bit_length() if mask else 6
        t['newCmp']+=6
        t['newDecision']+=1 # nonempty predicate, assuming branchless mask construction
        if not mask:continue
        t['columns']+=1
        t['oldInner']+=6
        t['warm']+=step<warm
        t['oldOwnChecks']+=(mask>>1).bit_count()
        t['newOwnChecks']+=1
        for lane in range(6):
            if lane==0 or step>=warm:
                t['specWrite']+=int(len(old[lane])<341)
                if mask & (1<<lane):
                    old[lane].append(lane*stride+step)
        bits=mask if step>=warm else (mask & 1)
        t['solo']+=bits.bit_count()==1
        t['newDecision']+=1 # record-loop entry
        while bits:
            lane=(bits & -bits).bit_length()-1
            bits &= bits-1
            new[lane].append(lane*stride+step)
            t['newDecision']+=1 # record-loop back edge
    assert old==new
    assert [i for ends in new for i in ends]==list(hits(data))
    assert max(map(len,new))<=341
    t['accepted']=sum(map(len,new))
    t['oldCmp']=t['oldOuter']+t['oldInner']
    t['savedCmp']=t['oldCmp']-t['newCmp']
    assert t['savedCmp']>=0
    t['sparse']+=t['accepted']*32<l
    return t
stats=defaultdict(Counter)
active={}
for family,sub in paths.items():
    root=opts.scratch/sub/'external'
    for row in (root/'index.tsv').read_text().splitlines():
        name,kind,n,m=row.split('\t')
        if kind!='mixed' or (family!='case' and '-long-' not in name):continue
        lang,band,size=name.split('-',2)
        keys=set()
        for i,line in enumerate((root/(name+'.rules')).read_text().splitlines()):
            for word in re.split('[~&|]',line):
                word=word.replace(r'\b','').removesuffix('{2,}')
                assert not any(ch in word for ch in '{}\\')
                keys.add(word if i%2==0 else word.translate(fold))
        words=[x.translate(fold).encode() for x in keys]
        folded=(len(words)>=4 and all(re.search(b'[a-z]',k) and not re.search(b'[A-Z]',k) for k in words)
                and (len(words)>64 or sum(len(k) for k in words)<=512)
                and len({k[0] for k in words if k[:1].isascii()})>=4)
        if not folded: continue
        assert max(map(len,words))<=64
        if family=='case':
            assert min(map(len,words))<4
            tags=['case',size,'initial' if lang in ('de','en') else 'held']
        else:
            assert min(map(len,words))>=4 and len(words)<=512
            if len(words)<=128:continue # sparse Quads
            tags=['other','rules' if family=='rules' else 'west']
        # Four initial ASCII values exclude a shared start. Any folded rare-byte
        # filter (<=3 bytes) can cover at most one ASCII letter in both cases.
        if len(words)<=100:
            assert not set.intersection(*(set(w) for w in words if re.fullmatch(b'[a-z]+', w)))
        # A loose upper bound on folded dense transitions, even without prefix sharing.
        width=1+len(set(b''.join(words)))
        assert width<=256 and 4*width*(1+sum(map(len,words)))<=10*1024*1024
        docs=(root/(name+'.docs')).read_text().splitlines()
        assert len(docs)==int(n)
        hits=automaton(words)
        overlap=max(map(len,words))-1
        total=Counter(fixtures=1)
        for doc in docs:
            if family!='case': assert len(doc.translate(fold).encode())>=4096
            total+=simulate(doc,overlap,hits)
        if total['blocks']:
            assert total['blocks']==len(docs)
            active[name]=tags[0]
        for tag in tags:
            stats[tag,band]+=total
            stats[tag,'all']+=total
fields='fixtures docs allBytes blocks bytes steps columns warm solo accepted oldOuter oldInner oldCmp newCmp savedCmp newDecision oldOwnChecks newOwnChecks specWrite sparse'.split()
print('group width',*fields)
for (tag,band),values in sorted(stats.items()):
    if tag not in ('case','case24','case128','case512','initial','held') and band=='all': continue
    print(tag,band,*(values[k] for k in fields))

print('Full-scan fixtures with modeled blocks',len(active))
(Path(__file__).resolve().parent/'active.tsv').write_text(''.join(f'{name}\t{tag}\n' for name,tag in sorted(active.items())))
