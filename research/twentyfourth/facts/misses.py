"""Independent short-document presence replay in raw and normalized scopes.
Compare alternative nomination orders and cheap necessary conditions only."""
from collections import Counter,defaultdict
from pathlib import Path
import csv
from model import O,families,parse,fold,approve
from report import rows

def merge(a,b):
    if a in b or b in a:return max(len(a),len(b))
    for n in range(min(len(a),len(b))-1,0,-1):
        if a.endswith(b[:n]) or b.endswith(a[:n]):return len(a)+len(b)-n
    return len(a)+len(b)

def check(lines,docs):
    _,facts,rules=parse(lines)
    fan=Counter()
    owners=defaultdict(list)
    for i,(p,v) in enumerate(rules):
        assert len(p+v)<=2 and p
        for f in p+v:
            owners[f].append(i)
            for w,g in facts[f][2]:fan[w]+=1
    degree=[max(fan[k] for k,g in alts) for raw,n,alts in facts]
    words=[[w.encode() for w,g in alts] for raw,n,alts in facts]
    widths=[min(map(len,ws)) for ws in words]
    lexical=lambda f:facts[f][2]
    schedules=[
        [min(p,key=lambda f:(degree[f],lexical(f))) for p,v in rules],
        [min(p,key=lambda f:(degree[f],-widths[f],lexical(f))) for p,v in rules],
        [min(p,key=lambda f:(-widths[f],degree[f],lexical(f))) for p,v in rules]]
    pending=[defaultdict(list) for _ in schedules]
    for table,schedule in zip(pending,schedules):
        for i,f in enumerate(schedule):table[f].append(i)
    # A private pair is conservative: exactly one rule consumes the arriving fact.
    bounds={}
    for i,(p,v) in enumerate(rules):
        if len(p)==2:
            a,b=p
            assert facts[a][0]==facts[b][0]
            bounds[i]=min(merge(u,v) for u in words[a] for v in words[b])
    roots=[{},{}]
    for f,(raw,count,alts) in enumerate(facts):
        for w,g in alts:
            trie=roots[raw]
            for c in w:trie=trie.setdefault(c,{})
            trie.setdefault(None,[]).append((f,g,count))
    def present(views):
        counts=Counter();ready=set()
        for text,root in zip(views,roots):
            for i,ch in enumerate(text):
                j=i
                node=root
                while j<len(text) and (node:=node.get(text[j])) is not None:
                    j+=1
                    for f,g,count in node.get(None,()):
                        if f not in ready and (not g or approve(text,i,j,g)):
                            counts[f]+=1
                            if counts[f]==count:ready.add(f)
        return ready
    C=Counter(sets=1)
    for text in docs:
        views=(text.translate(fold),text)
        ready=present(views)
        candidates=[[i for f in ready for i in t.get(f,())] for t in pending]
        keep={}
        for i in candidates[0]:
            p,v=rules[i]
            missing=[f for f in p if f not in ready]
            veto=any(f in ready for f in v)
            keep[i]='missing' if missing else 'veto' if veto else 'hit'
        n_hit=sum(k=='hit' for k in keep.values())
        C.update(docs=1,ready=len(ready),wins=n_hit,miss=not n_hit,candidates=len(keep))
        C['missing_candidates']+=sum(k=='missing' for k in keep.values())
        C['veto_candidates']+=sum(k=='veto' for k in keep.values())
        for label,cand in zip(('base','tie','longest'),candidates):
            C[label+'_checks']+=len(cand)
            C[label+'_miss_docs']+=not n_hit and bool(cand)
            if label!='base':
                C[label+'_removed']+=len(set(candidates[0])-set(cand))
                C[label+'_introduced']+=len(set(cand)-set(candidates[0]))
            for i,k in keep.items():
                if k=='hit':assert i in cand
        if n_hit or not keep:continue
        C['candidate_miss']+=1
        kinds=set(keep.values())
        label= 'both' if kinds=={'missing','veto'} else 'only_missing' if kinds=={'missing'} else 'only_veto' if kinds=={'veto'} else 'other'
        C[label]+=1
        sizes=[len(v.encode()) for v in views]
        byte_sets=[set(v.encode()) for v in views]
        for i,kind in keep.items():
            C['in_miss_'+kind]+=1
            if kind!='missing': continue
            f=schedules[0][i]
            partner=next(t for t in rules[i][0] if t!=f)
            raw=facts[f][0]
            private=len(owners[f])==1
            C['private']+=private
            # Static whole-view length rejects both endpoints.
            too_short=bounds[i]>sizes[raw]
            C['short']+=too_short
            C['private_short']+=private and too_short
            # Hypothetical exact byte vocabulary for the relevant view.
            no_key=all(not set(k).issubset(byte_sets[raw]) for k in words[partner])
            C['byte_absent']+=no_key
            C['private_byte_absent']+=private and no_key
    return C

def run():
    expected={r['name']:r for r in rows('model.tsv')}
    total=defaultdict(Counter)
    for family,rel in families.items():
        if family in ('books','vocab','software'):continue
        root=O.parent/rel/'external'
        for row in (root/'index.tsv').read_text().splitlines():
            name,kind,nd,nw=row.split('\t')
            if '-short-' not in name or kind!='mixed':continue
            lines=(root/(name+'.rules')).read_text().splitlines()
            docs=(root/(name+'.docs')).read_text().splitlines()
            c=check(lines,docs)
            for field in ('docs','ready','wins','miss','candidate_miss','candidates'):
                assert c[field]==int(expected[name][field]),(name,field,c[field],expected[name][field])
            total['all']+=c
            total[family]+=c
            if family=='rules':total[name.split('-')[-1]]+=c
    assert total['all']['candidate_miss']==2240
    for fields in ('sets docs ready candidates wins miss candidate_miss only_missing only_veto both other in_miss_missing in_miss_veto',
                   'missing_candidates veto_candidates in_miss_missing private short private_short byte_absent private_byte_absent',
                   'base_checks tie_checks tie_removed tie_introduced longest_checks longest_removed longest_introduced base_miss_docs tie_miss_docs longest_miss_docs'):
        print('family',fields)
        for label,c in sorted(total.items()):
            print(label,*(c[k] for k in fields.split()))
if __name__=='__main__':run()
