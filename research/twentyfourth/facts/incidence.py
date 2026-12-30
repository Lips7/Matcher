"""Independent graph oracle after all guard, count, and scope checks."""
from itertools import product
from collections import Counter
from dataclasses import dataclass
M=2**32-1
F=(0,32,64,97,M,M+1)
# Minima can come from different views. Equal starts require comparing ends.
P=dict(zip(F,[((3,11),8),((2,10),7),((3,7),4),((9,11),11),((2,7),5),((7,9),9)]))
@dataclass(frozen=True)
class Target:
    index:int
    external:int
    kind:str
    fact:int
def compile(rules,stats):
    heads={}
    links={}
    for i in reversed(range(len(rules))):
        p,v=rules[i]
        key=p[0]
        rest=p[1:]+v
        arg=rest[0] if rest else 0
        kind='complete' if not rest else 'general' if len(rest)>1 or arg>M else 'veto' if v else 'require'
        if key in heads: links[i]=heads[key]
        heads[key]=Target(i,M if i==len(rules)-1 else i*37,kind,arg)
        stats[kind]+=1
        if arg>M and len(rest)==1:stats['overflow_fallback']+=1
    def visit(f):
        entry=heads.get(f)
        while entry:
            yield entry
            entry=links.get(entry.index)
    for f in F:assert [e.index for e in visit(f)]==[i for i,(p,v) in enumerate(rules) if p[0]==f]
    return visit

def witness(order,visit,rules,compiled):
    proven=set()
    waiting={}
    for tick,f in enumerate(order):
        proven.add(f)
        if f%32 in waiting and waiting[f%32][0]==f:return tick,waiting[f%32][1]
        for e in visit(f):
            p,v=rules[e.index]
            if not compiled or e.kind=='general':
                if v:continue
                missing=[t for t in p if t not in proven]
            elif e.kind=='veto':continue
            elif e.kind=='complete' or e.fact in proven: missing=[]
            else:missing=[e.fact]
            if not missing:return tick,e.index
            if len(missing)==1:
                need=missing[0]
                waiting[need%32]=(need,e.index)
    return None
def run(rules,stats):
    stats['sets']+=1
    stats['rules']+=len(rules)
    visit=compile(rules,stats)
    for flags in product(range(2),repeat=len(F)):
        ready={f:P[f] for f,b in zip(F,flags) if b}
        want={}
        for i,(p,v) in enumerate(rules):
            if all(f in ready for f in p) and all(f not in ready for f in v):
                a,b=min(ready[f][0] for f in p)
                want[i]=(a,max(b,max(ready[f][1] for f in p)),M if i==len(rules)-1 else 37*i)
        for keys in [list(F),F[::-1],F[2:]+F[:2]]:
            order=[f for f in keys if f in ready]
            got={}
            for f in order:
                for t in visit(f):
                    stats['activations']+=1
                    if t.kind=='complete':required,veto=(),()
                    elif t.kind=='require':required,veto=(t.fact,),()
                    elif t.kind=='veto':required,veto=(),(t.fact,)
                    else:required,veto=rules[t.index][0][1:],rules[t.index][1]
                    anchor,last=ready[f]
                    for g in required:
                        if g not in ready:break
                        anchor=min(anchor,ready[g][0]);last=max(last,ready[g][1])
                    else:
                        if any(g in ready for g in veto):continue
                        assert t.index not in got
                        got[t.index]=(anchor[0],max(anchor[1],last),t.external)
            assert want==got and min(want.values(),default=None)==min(got.values(),default=None)
            stats['winners']+=len(got)
            stats['documents']+=1
            early=witness(order,visit,rules,True)
            assert early==witness(order,visit,rules,False)
            if early:
                assert early[1] in want
                stats['early']+=1
            stats['miss']+=not want
def main():
    stats=Counter()
    rules=[]
    for signs in product(range(3),repeat=len(F)):
        p=tuple(f for f,m in zip(F,signs) if m==1)
        v=tuple(f for f,m in zip(F,signs) if m==2)
        if p:rules.append((p,v))
    for p,v in rules:
        assert set(p).isdisjoint(v)
    for variants in (rules,[(p[::-1],v[::-1]) for p,v in rules[::-1]]):
        for group in (variants,
                      [(p,v) for p,v in variants if len(p)==2 and not v],
                      [(p,v) for p,v in variants if len(p)>2 and not v],
                      [(p,v) for p,v in variants if v],
                      [(p,v) for p,v in variants if len(p)==1 and len(v)==1]):
            run(group,stats)
    print(' '.join(f'{k}={v}' for k,v in sorted(stats.items())))
if __name__=='__main__':main()
