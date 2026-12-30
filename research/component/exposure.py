"""Replay completed facts and earliest no-veto witness. Do not log document text."""
from graph import *
def evaluate(docs,groups,facts,rules,ref):
    cc=components(facts,rules)
    C=Counter(sets=1,facts=len(facts),rules=len(rules),components=len(cc))
    role={}; owner={}
    n_state=0
    for comp,(fs,rs) in enumerate(cc):
        if len(fs)>4:kind='broad'
        elif all(rules[r][1] for r in rs):kind='veto'
        elif any(rules[r][1] for r in rs):kind='hybrid'
        elif len(fs)==1:kind='single'
        elif len(fs)==2 and len(rs)==1:kind='pair'
        else:kind='several'
        if len(fs)<=4:n_state+=1<<len(fs)
        for f in fs:
            role[f]=kind
            owner[f]=comp
    C['small']=int(all(len(fs)<=4 for fs,_ in cc))
    C['slots']=n_state
    fan=Counter()
    for p,v in rules:
        for f in p+v:
            for term,g in facts[f][2]:fan[term]+=1
    seed=[min(p,key=lambda f:(max(fan[k] for k,g in facts[f][2]),facts[f][2])) for p,v in rules]
    active=Counter(seed)
    keys=list(groups)
    for text in docs:
        normal=text.translate(fold)
        offset=0; src=[]; stop=[]
        for ch in text:
            n=len(norm.get(ch,ch))
            src.extend([offset]*n)
            offset+=1
            stop.extend([offset]*n)
        accepted=[]
        for key in keys:
            for x in positions(normal,key):
                y=x+len(key)
                a,b=src[x],stop[y-1]
                for term,row in groups[key].items():
                    for f,raw,n,g in row:
                        if raw:
                            if text[a:b]!=term or (g and not approve(text,a,b,g)):continue
                        elif g and not approve(normal,x,y,g):continue
                        accepted.append((y,x,f,n))
        accepted.sort()
        ready={}; counts=Counter(); notifications=[]
        for j,(_,_,f,n) in enumerate(accepted):
            counts[f]+=1
            if counts[f]<n or (n>1 and counts[f]>n):continue
            ready.setdefault(f,len(notifications))
            notifications.append(f)
        valid=[]; early=[]
        won=set(); poss=set()
        for i,(p,v) in enumerate(rules):
            if all(f in ready for f in p):
                poss.add(owner[p[0]])
                if any(f in ready for f in v):continue
                won.add(owner[p[0]])
                valid.append(i)
                if not v:early.append(max(ready[f] for f in p)+1)
        C.update(docs=1,total_notifications=len(notifications),ready=len(ready),wins=len(valid),miss=not valid,
          candidates=sum(active[f] for f in ready),eligible_early=bool(early),veto_only_result=bool(valid) and not early,
          active_comp=len(set(owner[f] for f in ready)),possible_comp=len(poss),winning_comp=len(won))
        for f in ready:C['ready_'+role[f]]+=1
        for r in valid:C['won_'+role[seed[r]]]+=1
        cut=min(early) if early else len(notifications)
        if early:C['early_'+role[notifications[cut-1]]]+=1
        partial=set()
        for f in notifications[:cut]:
            k=role[f]
            C['calls']+=1
            C[k]+=1
            if f in partial:continue
            C['fresh']+=1
            partial.add(f)
            if active[f]:
                C['queued_if_no_return']+=1
                if k in ('single','pair','several'):C['nominations_unneeded_if_no_return']+=1
        if not early:
            C['final_candidates']+=sum(active[f] for f in ready)
            C['final_candidates_removed']+=sum(active[f] for f in ready if role[f] in ('single','pair','several'))
    for k in ('docs','ready','wins','miss','candidates'):
        assert C[k]==int(ref[k]),(ref['name'],k,C[k],ref[k])
    return C

def main():
    groupsum=defaultdict(Counter)
    result={}
    for name,family,w,docs,groups,facts,rules,ref in corpus():
        if w=='long':continue
        c=evaluate(docs,groups,facts,rules,ref)
        result[name]=(family,w,c)
        if ordinary(family):groupsum['ordinary',w]+=c
        if family in ('west','hold','confirm'):groupsum['mixed',w]+=c
        else:groupsum[family,w]+=c
    fields=sorted(set().union(*(set(c) for c in groupsum.values())))
    with (BASE/'results.tsv').open('w') as out:
        print('name','family','width',*fields,file=out,sep='\t')
        for name,(family,w,c) in sorted(result.items()):
            print(name,family,w,*(c[k] for k in fields),file=out,sep='\t')
    for cols in ['sets docs eligible_early miss veto_only_result calls fresh single pair several hybrid veto broad final_candidates final_candidates_removed',
        'sets small slots facts rules components ready ready_single ready_pair ready_several ready_hybrid ready_veto ready_broad',
        'sets total_notifications ready active_comp possible_comp winning_comp candidates wins won_single won_pair won_several won_hybrid won_veto won_broad']:
        print('family width',cols)
        for (fam,w),c in sorted(groupsum.items()):print(fam,w,*(c[k] for k in cols.split()))
if __name__=='__main__':main()
