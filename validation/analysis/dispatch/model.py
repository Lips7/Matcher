"""Offline accepting-state census. No execution of Matcher, no new timings.
Requires the external archives referenced by the 14th/15th grammar reader.
"""
import csv,sys
from pathlib import Path
from collections import defaultdict,Counter
from bisect import bisect_left
from hashlib import sha256
HERE=Path(__file__).resolve().parent
O=HERE.parents[1]
sys.path.insert(0,str(O/'fifteenth/design'))
from plan import Machine,parse,fold,norm,approve,families,S

def rows(path):
    with path.open() as f:return list(csv.DictReader(f,delimiter='\t'))
weights={tuple(x['cell'].split('/')[1:]):float(x['ns']) for x in rows(O/'fifteenth/costs/weights.tsv') if not x['cell'].split('/')[2].startswith('batch')}
assert len(weights)==1548
routes={r['name']:r for r in rows(O/'fifteenth/independent/reach.tsv')}
blocks={r['name']:r for r in rows(O/'eleventh/stream-review/routes.tsv')}
history={r['name']:r for r in rows(O/'fifteenth/design/plan.tsv')}
NEVER=1<<50

def make_index(m,facts,rules):
    # Reverse lexicographic order of distinct NORMALIZED BYTE STRINGS.
    ordered=sorted(set(k[::-1] for k in m.keys))
    ranks={k[::-1]:i for i,k in enumerate(ordered)}
    m.rank={u:ranks[m.keys[ps[0]]] for u,ps in enumerate(m.ends) if ps}
    statecount=Counter()
    for u in m.rank:
        for p in m.ends[u]:statecount[p]+=1
    m.lohi=[]
    byfact=defaultdict(list)
    for p,(k,w,rs) in enumerate(m.entries):
        a,b=ranks[k],bisect_left(ordered,k[::-1]+b'\xff')
        assert ordered[a:b] and all(s.startswith(k[::-1]) for s in ordered[a:b])
        m.lohi.append((a,b,statecount[p]))
        for f,raw,t,g in rs:byfact[f].append(p)
    # Each exact head in the reverse interval emits the corresponding suffix
    # with every alias. Compare the inverse and forward relations exactly.
    byrank=Counter(m.rank.values())
    cum=[0]
    for r in range(len(ordered)):cum.append(cum[-1]+byrank[r])
    for a,b,n in m.lohi:assert n==cum[b]-cum[a]
    for u,r in m.rank.items():
        assert len(set(m.ends[u]))==len(m.ends[u])
        for p in m.ends[u]:
            a,b,n=m.lohi[p]
            assert a<=r<b
    # One owner per positive fact, as in Starts::build. An unresolved use
    # can only lower the cutoff. A second trial also allows a two-way OR.
    m.action=[]
    for width in (1,2):
        actions={}
        positive=0
        for owner,(pos,veto) in enumerate(rules):
            all_terms=pos+veto
            for i,f in enumerate(pos):
                positive+=1
                raw,t,alts=facts[f]
                op=None
                if f not in actions:
                    if len(all_terms)==1 and t==1:op=('complete',owner,())
                    elif len(all_terms)==1 and t==2 and len(alts)==1 and not alts[0][1]:
                        op=('repeat',owner,byfact[f])
                    elif len(all_terms)==2 and t==1:
                        other=all_terms[1-i]
                        r,n,words=facts[other]
                        if n==1 and len(words)<=width and all(not guard for term,guard in words):
                            assert r==raw
                            op=('veto' if veto else 'require',owner,byfact[other])
                actions[f]=op
        admitted=sum(a is not None for a in actions.values())*4>=3*positive
        m.action.append((admitted,actions))
    m.facts=facts
    m.rules=rules

def document(m,text):
    flat=text.translate(fold)
    data=flat.encode()
    # Attach the supplying source scalar to every normalized byte. Scalar
    # offsets have the same comparison order as original UTF-8 byte starts.
    src=[];trans=[]
    for a,ch in enumerate(text):
        for y in norm.get(ch,ch):
            n=len(y.encode())
            src.extend([a]*n)
            trans.extend([len(trans) and trans[-1]+1 or 0]*n)
    assert len(data)==len(src)
    assert len(flat)==(trans[-1]+1 if trans else 0)
    heads=[];accepted=defaultdict(list)
    done=set();hits=Counter();c=Counter(docs=1,bytes=len(data))
    retire=len(text.encode())>=384 and m.counted
    u=0
    for j,b in enumerate(data,1):
        while u and b not in m.edges[u]:u=m.fail[u]
        u=m.edges[u].get(b,0)
        if not m.ends[u]:continue
        output=[]
        for p in m.ends[u]:
            k,w,targets=m.entries[p]
            off=j-len(k)
            left,right=src[off],src[j-1]+1
            ok=[]
            c['reports']+=1
            complete=retire
            if p not in done:c['live']+=1
            for f,raw,n,g in targets:
                if p not in done:c['targets']+=1
                valid=not raw or text[left:right]==w
                valid=valid and (not g or (approve(text,left,right,g) if raw else approve(flat,trans[off],trans[j-1]+1,g)))
                ok.append((f,raw,valid))
                if valid:
                    accepted[f].append((left,right))
                    hits[f]+=1
                    if p not in done:c['approved']+=1
                    if n>1 and hits[f]!=n:complete=False
                else:complete=False
            if complete:done.add(p)
            output.append((p,left,right,ok))
        heads.append((u,j,output))
    c['heads']=len(heads)
    # Independent complete reduction after acceptance, including partial
    # counts and uncounted alternatives with earlier ends than their anchors.
    proved={f:(min(x),x[m.facts[f][1]-1][1]) for f,x in accepted.items() if len(x)>=m.facts[f][1]}
    truth=None
    for rid,(pos,veto) in enumerate(m.rules):
        if all(f in proved for f in pos) and not any(f in proved for f in veto):
            start,end=min(proved[f][0] for f in pos)
            score=(start,max(end,max(proved[f][1] for f in pos)),rid)
            if truth is None or score<truth:truth=score
    c['wins']=int(truth is not None)
    return src,heads,truth,c

def simulate(m,text,doc,width,budget,only_one=False):
    src,heads,truth,orig=doc
    active,actions=m.action[width-1]
    if not active:return Counter()
    c=Counter(orig)
    blocked=NEVER
    best=None
    def probe(keys,raw,start):
        if c['probes']>=budget:
            c['budget_hit']=1
            return False,None
        if only_one and any(m.lohi[p][2]!=1 for p in keys):
            c['many_hit']=1
            return False,None
        c['probes']+=1
        single=all(m.lohi[p][2]==1 for p in keys)
        c['single']+=single
        for h in range(start,len(heads)):
            u,end,outputs=heads[h]
            c['state_steps']+=1
            c['single_steps']+=single
            r=m.rank[u]
            for p in keys:
                c['tests']+=1
                a,b,n=m.lohi[p]
                if n!=1:
                    # Actual patch reuses the original output chain when a
                    # spelling belongs to multiple DFA heads.
                    for rowid,*_ in outputs:
                        c['multi_links']+=1
                        if rowid==p:break
                if not a<=r<b:continue
                c['probe_hits']+=1
                key,w,rs=m.entries[p]
                if raw and text[src[end-len(key)]:src[end-1]+1]!=w:continue
                return True,src[end-1]+1
        return True,None
    reason=None
    for h,(u,j,outputs) in enumerate(heads):
        # Strict bound BEFORE consuming this head. An unseen suffix can
        # tie on projected start or inside an expansion of a source scalar.
        lower=src[max(0,j-m.maxlen)]
        if best is not None and best[0]<min(lower,blocked):break
        if blocked<lower:
            reason='blocked'
            break
        c['front_heads']+=1
        for p,left,right,targets in outputs:
            c['front_reports']+=1
            if best is not None and left>best[0]:continue
            for f,raw,valid in targets:
                c['front_targets']+=1
                if not valid or f not in actions:continue
                op=actions[f]
                if op is None:
                    blocked=min(blocked,left)
                    continue
                kind,owner,keys=op
                if best is not None and (left,right,owner)>=best:continue
                stop=right
                if keys:
                    ok,e=probe(keys,raw,h+1 if kind=='repeat' else 0)
                    if not ok:
                        blocked=min(blocked,left)
                        continue
                    if kind=='veto':
                        if e is not None:continue
                    else:
                        if e is None:continue
                        stop=max(stop,e)
                hit=(left,stop,owner)
                if best is None or hit<best:best=hit
    if blocked<NEVER and (best is None or blocked<=best[0]):reason='blocked'
    if reason is not None:
        c['fallback']+=1
        for x in ('heads','reports','targets','approved'):
            c['extra_'+x]+=orig[x]
    else:
        assert best==truth,(best,truth)
        c['proved']+=best is not None
        c['empty']+=best is None
    c['new_targets']=c['front_targets']+c['extra_targets']+c['probe_hits']
    c['new_reports']=c['front_reports']+c['extra_reports']
    return c

def staged():
    for family,sub in families.items():
        base=S/sub/'external'
        for line in (base/'index.tsv').read_text().splitlines():
            name,kind,nd,nw=line.split('\t')
            if kind!='mixed':continue
            r=routes[name]
            if r['width']=='long' or not int(r['active']):continue
            groups,facts,rules=parse((base/(name+'.rules')).read_text().splitlines())
            docs=(base/(name+'.docs')).read_text().splitlines()
            m=Machine(groups);make_index(m,facts,rules)
            if not m.action[1][0]:continue
            # Use saved route/label gates. Do not assume a scalar fallback,
            # a consumed prefix, a long-input frontier miss, or Quads handoff.
            docs=[t for t in docs if 0<len(t.encode())<1024 and 0<len(t.translate(fold).encode())<=8192]
            if r['family']=='software' and not m.remap and not m.counted:
                docs=[t for t in docs if any(ch in norm and not ch.isascii() for ch in t)]
                assert len(docs)<=int(r['through'])
            if r['family'] not in ('folded_case','books','vocab','software'):
                docs=[t for t in docs if len(t.encode())>=384]
                assert len(docs)<=int(r['through'])
            if not docs:continue
            category=r['family']
            if category in ('books','vocab','software'):pass
            elif category!='folded_case':category='other'
            yield name,category,r['width'],m,docs

def run():
    settings=[(1,4,False),(2,4,False),(2,1,False),(2,2,False),(2,4,True)]
    result=defaultdict(Counter)
    memory=defaultdict(list)
    detailed=[]
    unique=defaultdict(set)
    for name,family,width,m,docs in staged():
        agg=defaultdict(Counter)
        for t in docs:
            doc=document(m,t)
            n=doc[3]['bytes']
            b=blocks[name]
            if b['filtered']=='0' and (n>=384 or n>=128 and m.maxlen<=n//12):
                doc[3]['blocked']=1
                doc[3]['block_heads']=len(doc[1])
            else:
                assert len(doc[1])<=341
            for key in settings:
                c=simulate(m,t,doc,*key)
                if not c:continue
                agg[key]+=c
                for bucket in ([family,'ordinary'] if family in ('folded_case','other') else [family]):
                    result[bucket,width,key]+=c
                    unique[bucket,width].add(sha256(t.encode()).digest())
        if family=='folded_case':
            actual=agg[settings[0]]
            assert actual['docs']==int(history[name]['docs'])
            for a,b in [('heads','heads_seen'),('reports','reports'),('approved','delivered'),('targets','targets')]:
                assert actual[a]==int(history[name][b]),(name,a,actual[a],history[name][b])
        for key,c in agg.items():
            for bucket in ([family,'ordinary'] if family in ('folded_case','other') else [family]):
                totals=result[bucket,width,key]
                totals['sets']+=1
                if (name,'find') in weights:
                    totals['cost']+=weights[name,'find']
                    totals['frac']+=weights[name,'find']*len(docs)/int(routes[name]['docs'])
        if width=='medium' or width=='all':
            nf=len(m.facts);np=len(m.entries);nh=len(m.heads)
            memory[family].append((nf,np,nh,8*nf+16))
        for key,c in agg.items():
            detailed.append([name,family,width,*key,*[c[k] for k in cols]])
    with (HERE/'counts.tsv').open('w') as out:
        print('name','family','width','max_or','budget','single_only',*cols,sep='\t',file=out)
        for row in detailed:print(*row,sep='\t',file=out)
    print('category length max_or budget single_only unique',*cols,'find_cpu% find_cpu_scaled% all_cpu_scaled%')
    for (cat,width,key),c in sorted(result.items()):
        if cat!='ordinary' and key not in settings[:2]:continue
        cost=sum(v for (n,a),v in weights.items() if f'-{width}-' in n and a=='find')
        allcost=sum(v for (n,a),v in weights.items() if f'-{width}-' in n)
        print(cat,width,*key,len(unique[cat,width]),*(c[k] for k in cols),f"{c['cost']/max(1,cost):.2%}",f"{c['frac']/max(1,cost):.2%}",f"{c['frac']/max(1,allcost):.2%}")
    print('category dictionaries facts patterns heads bytes max_bytes')
    for cat,v in sorted(memory.items()):print(cat,len(v),*map(sum,zip(*v)),max(t[3] for t in v))
cols='sets docs bytes heads reports live targets approved wins proved empty fallback probes single state_steps single_steps tests probe_hits budget_hit many_hit front_heads front_reports front_targets extra_reports extra_targets extra_approved new_reports new_targets multi_links blocked block_heads'.split()
if __name__=='__main__':run()
