"""Independent truth-table oracle for physical component routing; no engine used."""
from itertools import product
from collections import Counter
from graph import components
K=4

def compile_truth(rules):
    n=1+max(f for p,v in rules for f in p+v)
    cc=components(range(n),rules)
    policy={}
    tables=[]
    for fs,rs in cc:
        if not rs:continue
        if len(fs)>K:
            for f in fs:policy[f]=None
            continue
        masks={f:1<<i for i,f in enumerate(fs)}
        table=[]
        for state in range(1<<len(fs)):
            valid=[]
            for r in rs:
                p,v=rules[r]
                if all(state&masks[f] for f in p) and all(not state&masks[f] for f in v):
                    valid.append(r)
            early=next((r for r in valid if not rules[r][1]),None)
            table.append((early,valid))
        for f in fs:policy[f]=(len(tables),masks[f])
        tables.append(table)
    return policy,tables

def validate(rules,tally):
    policy,tables=compile_truth(rules)
    uses=Counter(f for p,v in rules for f in p+v)
    solo={};mate={}
    for i,(p,v) in enumerate(rules):
        if v:continue
        if len(p)==1 and uses[p[0]]==1:solo[p[0]]=i
        if len(p)==2 and p[0]!=p[1] and all(uses[f]==1 for f in p):
            a,b=p
            mate[a]=(b,i);mate[b]=(a,i)
    ids=list(uses)
    limit=5 if len(ids)<=4 else 4
    for events in product(ids,repeat=limit):
        tally['docs']+=1
        all_seen=set(); broad=set();pending=set()
        states=[0]*len(tables)
        direct=set(); general=set()
        early_direct=None
        for f in events:
            all_seen.add(f)
            t=policy[f]
            if t is None:broad.add(f)
            else:
                idx,b=t
                states[idx]|=b
                if tables[idx][states[idx]][1]:pending.add(idx)
            # Second, cheaper plan. Only operate when every fact of
            # the component comes through this exact witness collector.
            if f in solo:
                early_direct=solo[f]
            elif f in mate:
                other,i=mate[f]
                if other in direct:early_direct=i
                direct.add(f)
            else:
                general.add(f)
            exact=set(i for i,(p,v) in enumerate(rules) if set(p)<=all_seen and not set(v)&all_seen)
            permanently={i for i in exact if not rules[i][1]}
            fallback=set(i for i,(p,v) in enumerate(rules) if set(p)<=broad and not set(v)&broad)
            terminal=set(fallback)
            instant={i for i in fallback if not rules[i][1]}
            for i in pending:
                found,done=tables[i][states[i]]
                if found is not None:instant.add(found)
                terminal.update(done)
            assert exact==terminal and instant<=permanently and bool(instant)==bool(permanently)
            if early_direct is not None:
                assert early_direct in permanently
            else:
                generic=set(i for i,(p,v) in enumerate(rules) if set(p)<=general and not set(v)&general)
                assert exact==generic
            tally.update(prefixes=1,possible=bool(exact),early=bool(instant),cheap=early_direct is not None)
    tally['graphs']+=1

if __name__=='__main__':
    graphs=[
      [([0],[]),([1,2],[]),([3],[2])],
      [([0,1],[]),([2,3],[])],
      [([0,1,2],[3]),([1],[2]),([2],[1]),([0],[3])],
      [([0],[1]),([1],[2]),([2],[3]),([3],[0])],
      [([0],[1]),([0,2],[]),([2,3],[]),([3],[0])],
      [([0],[1]),([1],[]),([1],[2]),([2],[3]),([3],[0])],
      [([0],[1]),([2,3],[]),([4,5],[]),([6],[])],
      [([0,1],[2,3]),([2],[4]),([5,6],[])],
      [([0,1,2,3,4],[]),([2,3],[]),([5,6],[])],
    ]
    tally=Counter()
    for rules in graphs:validate(rules,tally)
    print(' '.join(f'{k}={v}' for k,v in sorted(tally.items())))
