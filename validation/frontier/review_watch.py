"""Event-level checks for watch26. Standard library only.

An event is (projected end, spelling ID, verified fact IDs). The per-spelling
subscriber set includes rejected guards/raw aliases. Interval projections are
monotone and can duplicate source intervals or skip deleted bytes.
"""
from collections import defaultdict,Counter
from pathlib import Path
from random import Random
import hashlib
here=Path(__file__).resolve().parent
base=here.parents[1]
def tagged(body):
    return [s for s in body.splitlines() if not s.startswith(('index ','@@ '))]
if __name__=='__main__':
    v26=(here.parent/'watch26-all.patch').read_bytes()
    assert tagged(v26.decode())==tagged((base/'nineteenth/watch19-all.patch').read_text())
    print('watch26',hashlib.sha256(v26).hexdigest(),'same patch bodies as watch19')
S=1<<63
def bit(p):return 1<<(p%63)
def compile_dependencies(rules,minimum,edges,mutant):
    keys=Counter()
    pending=Counter()
    for p,targets in edges.items():
        for f in targets:
            keys[f]|=bit(p)
            if minimum.get(f,1)>1 and mutant!='count':pending[f]|=bit(p)
    # Build with the two linear scans under review.
    for _,(yes,no) in rules.items():
        if len(yes)==1 and not no:
            pending[yes[0]]|=S
            continue
        first=0
        for f in yes:
            pending[f]|=first
            first|=keys[f]
        last=0
        if mutant!='veto':
            for f in no:last|=keys[f]
        for f in reversed(yes):
            pending[f]|=last
            last|=keys[f]
        if mutant=='cancel':
            for f in yes:pending[f]&=~keys[f]
    # Independent per-role dependency relation. Check each bit, not just
    # whether a random candidate happens to beat the final winner.
    if mutant is None:
        for f in keys:
            needed=set()
            sufficient=False
            if minimum.get(f,1)>1:needed.add(f)
            for yes,no in rules.values():
                for i,t in enumerate(yes):
                    if t!=f:continue
                    needed.update(yes[:i]+yes[i+1:]+no)
                    sufficient |= len(yes)==1 and not no
            actual=pending[f]
            expected=S if sufficient else 0
            for p,row in edges.items():
                if needed.intersection(row):expected|=bit(p)
            assert actual==expected
    return pending
def finish(rules,minimum,observed):
    candidates=[]
    for rid,(pos,veto) in rules.items():
        satisfied=lambda f:len(observed[f])>=minimum.get(f,1)
        if not all(map(satisfied,pos)) or any(map(satisfied,veto)):continue
        a,b=min(min(observed[f]) for f in pos)
        last=max(observed[f][minimum.get(f,1)-1][1] for f in pos)
        candidates.append((a,max(b,last),rid))
    return sorted(candidates)
def play(rules,minimum,edges,widths,source,events,retire=False,mutation=None,full=False):
    d=compile_dependencies(rules,minimum,edges,mutation)
    maximum=max(widths.values())
    blocked=set()
    active=None;pending=0;upper=None;totals=Counter()
    seen=defaultdict(list)
    for e,p,ok in events:
        start=source[e-widths[p]][0]
        end=source[e-1][1]
        if not full and active is None and upper is not None and e>maximum:
            lo=source[e-maximum][0] if mutation!='offset' else e-maximum
            if lo>upper or (lo==upper and mutation=='tie'):
                totals['cut']+=1
                active=pending & (S-1)
                if not active:totals['stop']+=1;break
        if active is not None and not active&bit(p):
            totals['dropped']+=1
            continue
        if p in blocked:totals['retired']+=1;continue
        complete=retire
        for f in edges[p]:
            if f not in ok:
                if mutation=='unchecked' and d[f]&S:upper=start
                complete=False
                continue
            seen[f].append((start,end))
            n=minimum.get(f,1)
            crossed=len(seen[f])==n
            complete&=n==1 or crossed
            if active is not None:continue
            if mutation!='only_complete' or crossed:pending|=d[f]
            if (crossed or mutation=='early') and d[f]&S:
                upper=start if upper is None else min(upper,start)
        if complete:blocked.add(p)
    return finish(rules,minimum,seen),totals
def check(args,mutation=None):
    if mutation!='reordered':
        assert all(a[0]<=b[0] for a,b in zip(args[-1],args[-1][1:]))
    truth,_=play(*args,full=True)
    x=Counter()
    for retirement in (False,True):
        result,c=play(*args,retire=retirement)
        assert result[:1]==truth[:1],(args,truth,result)
        assert result==truth or c['cut']
        x.update(c);x['different_full']+=result!=truth
    if mutation:
        if mutation=='reordered':
            shuffled=(*args[:-1],[args[-1][i] for i in (0,2,1)])
            result,_=play(*shuffled)
        else:result,_=play(*args,mutation=mutation)
        assert result[:1]!=truth[:1],(mutation,truth,result)
        print(mutation,'reference',truth[:1],'mutated',result[:1])
    x['trials']=2
    return x
def examples():
    identity=[(i,i+1) for i in range(40)]
    tie=({2:([0],[]),1:([1],[])},{},{0:[0],1:[1]},{0:1,1:1},[(0,2),(0,2)],[(1,0,[0]),(2,1,[1])])
    check(tie,'tie')
    check(tie,'offset')
    count=({0:([0],[]),2:([2],[])},{0:2},{1:[0],2:[2],3:[0]},{1:1,2:1,3:1},identity,[(1,1,[0]),(2,2,[2]),(3,3,[0])])
    check(count,'count')
    check(count,'only_complete')
    check((*count[:-1],count[-1][:2]),'early')
    check((tie[0],{},tie[2],tie[3],identity,[(1,0,[]),(2,1,[1])]),'unchecked')
    late=({0:([0],[1]),1:([2],[])},{},{0:[0],63:[1],1:[2]},{0:1,63:1,1:1},identity,[(1,0,[0]),(2,1,[2]),(3,63,[1])])
    check(late,'veto')
    check(late,'cancel')
    # An unordered callback can advance the cutoff past an unseen tie.
    # Make the same source scalar own both early starts. With end order
    # the lower ID must still be seen before advancing the cutoff.
    q=({5:([0],[]),1:([1],[]),6:([2],[])},{},{0:[0],1:[1],2:[2]},{0:1,1:1,2:1},[(0,2),(0,2),(2,3)],[(1,0,[0]),(2,1,[1]),(3,2,[2])])
    check(q,'reordered')
    # A later spelling may be kept solely because it collides with an
    # earlier conjunction. Its own late veto can be suppressed harmlessly
    # for find. All-results reuse would fabricate another winner.
    unsafe_all=({1:([0,1],[]),2:([2],[]),3:([3],[4])},{},
        {0:[0],1:[1],2:[2],64:[3],4:[4]},{i:1 for i in [0,1,2,64,4]},identity,
        [(1,0,[0]),(2,2,[2]),(3,64,[3]),(4,4,[4])])
    assert check(unsafe_all)['different_full']==2
    print('all-results counterexample reference',play(*unsafe_all,full=True)[0],'pruned',play(*unsafe_all)[0])
def random_suite():
    rng=Random(73529791)
    totals=Counter()
    for trial in range(4096):
        facts=list(range(7))
        pids=[0,1,3,4,19,62,63,64,126,190]
        widths={p:rng.randrange(1,5) for p in pids}
        edges={p:rng.sample(facts,rng.randrange(1,4)) for p in pids}
        for f,p in enumerate(pids[:7]):
            if f not in edges[p]:edges[p].append(f)
        threshold={f:rng.randrange(1,4) for f in facts}
        threshold[0]=1
        rules={2**32-1:([0],[]),18:([1],[]),4:([2,3],[1]),9:([1,2],[0]),1:([4,5,6,0],[3])}
        for rid in [12,3,5]:
            used=rng.sample(facts,rng.randrange(1,6))
            n=rng.randint(1,len(used))
            rules[rid]=(used[:n],used[n:])
        if trial%3:
            # Separate rule clusters avoid saturating every dependency bit
            # before a winner has been seen. Keep aliases and OR counts.
            rules={2**32-1:([0],[]),2:([1],[]),7:([2,3],[]),5:([4],[5]),3:([6],[])}
            edges={p:[j%7] for j,p in enumerate(pids)}
            if trial%3==2:
                rules[4]=([6,1],[0,2])
                edges[3].append(0)
        source=[];origin=0
        for j in range(7):
            width=rng.randint(1,4)
            source.extend([(origin,origin+width)]*rng.randint(1,6))
            origin+=width+rng.randint(0,2)
        events=[]
        for e in range(1,len(source)+1):
            for p in rng.sample(pids,rng.randrange(4)):
                if e<widths[p]:continue
                accepted=[f for f in edges[p] if rng.randrange(3)]
                events.append((e,p,accepted))
        totals.update(check((rules,threshold,edges,widths,source,events)))
    assert totals['dropped']>1000 and totals['different_full']>10
    print('retire on/off',dict(totals))
if __name__=='__main__':
    examples()
    random_suite()
