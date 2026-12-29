"""Static group-DFA reach and unsigned raw lexical acceptance counts on staged files."""
from pathlib import Path
from collections import Counter,defaultdict
import csv,re
root=Path(__file__).resolve().parent
scratch=Path('/workspace/scratch')
base=root.parent/'stream-next'/'trial'
table=str.maketrans(dict(s.split('\t',1) for s in (base/'matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines()))
with (root.parent/'structure'/'rows.tsv').open() as f:
    prior={r['name']:r for r in csv.DictReader(f,delimiter='\t')}
known=dict(s.split('\t') for s in (root.parent/'evidence'/'active.tsv').read_text().splitlines())
stats={}
roots={'novel':'continuum/unstable/novel','language':'continuum/unstable/language','natural':'rethink/mine/compounds','rules':'horizon/scope-log/ordinary','held':'ongoing/tenth/held/data'}

def check(path,name,kind,nd,hook=None):
    lang,width,band=name.split('-',2)
    docs=(path/(name+'.docs')).read_text().split('\n')[:nd]
    if kind!='mixed':
        assert band=='raw64'
        return dict(route='quads',docs=nd)
    raw=(path/(name+'.rules')).read_text().splitlines()
    terms={w.translate(table) if i%2 else w for i,r in enumerate(raw)
           for t in re.split('[~&|]',r) for w in (t.replace(r'\b','').removesuffix('{2,}'),)}
    aliases=any(w.translate(table)!=w for w in terms)
    keys=sorted(w.translate(table).encode() for w in terms)
    assert all(k for k in keys)
    assert aliases==bool(int(prior[name]['remap']))
    alphabet={b for w in keys for b in w}
    starts={w[0] for w in keys}
    maxlen=max(map(len,keys));minlen=min(map(len,keys))
    asm=keys[0][0]<128
    folded=bool(int(prior[name]['foldOK']))
    if folded:starts|={b-32 for b in starts if 97<=b<=122}
    # Physical width and power-of-two budget width are distinct.
    count=1;prev=b''
    for w in keys:
        common=0
        for a,b in zip(w,prev):
            if a!=b:break
            common+=1
        count+=len(w)-common;prev=w
    physical=count*4*(len(alphabet)+1)
    budget=count*4*(1<<len(alphabet).bit_length())
    filtered=len(starts)<=3
    common_first=len({k.decode()[0] for k in keys})==1
    assert not common_first,name
    if lang=='held' and band!='control64':
        method='quad-tail' if width in ('pyo','jni') and band=='mix128' else 'quads'
    elif name in known or (lang=='held' and band=='control64'):
        method='folded'
    elif folded:
        # Other eligible sets are the short or Quads-admitted controls.
        method='short' if width=='short' else 'quads'
    elif aliases and not asm and budget<=1<<20:
        method='remapped'
    elif (asm or len(keys)<=100) and budget<=10<<20:
        method='standard'
    else:method='nonDfa'
    metrics=Counter(docs=nd,keys=len(keys),starts=len(starts),minimum=minlen,maximum=maxlen,folded=folded,remap=aliases,budget=budget,table=physical,filtered=filtered)
    if method in ('folded','remapped','standard'):
        # In the small groups, an additional rare-byte filter is impossible
        # when four words are pairwise disjoint even before case expansion.
        if len(keys)<=100 and not filtered:
            used=set();cover=0
            for w in sorted(keys,key=len):
                if used.isdisjoint(w):
                    cover+=1;used.update(w)
            metrics['mayRare']=int(cover<4)
        for text in docs:
            data=text.translate(table).encode()
            metrics['allBytes']+=len(data)
            if maxlen>64 or (len(data)<384 and (len(data)<128 or maxlen>len(data)//12)):continue
            if not asm:
                initial=next((i for i in range(0,len(data),64) if not data[i:i+64].isascii()),len(data))
            else:initial=0
            body=data[initial:]
            if filtered:
                if len(body)<4096:continue
                def dense(start,stride):
                    return all(not starts.isdisjoint(data[start+j*stride:start+j*stride+64]) for j in range(4))
                if not dense(0,64) and not dense(len(data)//2,len(data)//8):continue
            if not body:continue
            metrics['admit']+=1;metrics['bytes']+=len(body)
            ends=set()
            for w in set(keys):
                i=body.find(w)
                while i>=0:
                    ends.add(i+len(w));i=body.find(w,i+1)
            if hook is not None: hook(name, len(body), ends, maxlen-1)
            metrics['accept']+=len(ends)
            metrics['acceptChunks']+=len({(j-1)//16 for j in ends})
            # Old collector pays one outer accepting branch per staggered six-lane column.
            stride=(len(body)-(maxlen-1))//6
            w=len(body)-5*stride
            metrics['columns']+=len({(j-1) if j<=w else (j-1-w)%stride+w-stride for j in ends})
            metrics['steps']+=w
    return dict(route=method,**metrics)

if __name__=="__main__":
    for tag,subdir in roots.items():
        path=scratch/subdir/'external'
        for line in (path/'index.tsv').read_text().splitlines():
            name,kind,nd,nw=line.split('\t')
            if kind!='mixed' and tag!='held':continue
            stats[name]=check(path,name,kind,int(nd))
    cols='route docs folded remap keys starts minimum maximum budget table filtered mayRare admit allBytes bytes accept steps columns acceptChunks'.split()
    print('name',*cols,sep='\t')
    for name,c in sorted(stats.items()):print(name,*(int(c[k]) if isinstance(c.get(k),bool) else c.get(k,0) for k in cols),sep='\t')
