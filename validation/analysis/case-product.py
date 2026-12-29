"""Optional compact automata check for the archived case-variety fixtures."""
from collections import Counter,defaultdict,deque
from case_model import AC,find_key,folded_eligible,inputs,words
args,m,norm=inputs(__doc__)
def minimize(rows,outputs):
    # Iterate equal output and equal successors (Moore), or equal labeled
    # outgoing transitions (Mealy) to the coarsest stable partition.
    def compact(on_edge):
        previous=None
        groups=[0]*len(rows)
        while True:
            table={}
            labels=[(out,p) for out,p in zip(outputs,groups)] if on_edge else groups
            nxt=[]
            for out,row in zip(outputs,rows):
                targets=tuple(map(labels.__getitem__,row))
                signature=targets if on_edge else (out,targets)
                nxt.append(table.setdefault(signature,len(table)))
            n=len(table)
            if n==previous:return n
            previous,groups=n,nxt
    return compact(False),compact(True)
def analyze(raw,folded,merged):
    a=AC([(w,w) for w in raw]);b=AC([(w,w) for w in folded])
    cols=sorted({(c if c in a.letters else 0,find_key(c) if find_key(c) in b.letters else 0) for c in range(256)})
    a.complete([x for x,_ in cols]);b.complete([y for _,y in cols])
    seen={(0,0):0};todo=deque(seen)
    rows=[];outputs=[];intern={}
    while todo:
        x,y=todo.popleft()
        out=tuple(a.out[x]),tuple(b.out[y])
        outputs.append(intern.setdefault(out,len(intern)))
        r=[]
        for t in zip(a.rows[x],b.rows[y]):
            if t not in seen:seen[t]=len(seen);todo.append(t)
            r.append(seen[t])
        rows.append(r)
    moore,mealy=minimize(rows,outputs)
    merged.complete([0,*sorted(merged.letters)])
    known={};emitted=[]
    for out in merged.out:
        key=tuple(out)
        emitted.append(known.setdefault(key,len(known)))
    cm,ce=minimize(merged.rows,emitted)
    orig=len(merged.letters)+1
    return Counter(sets=1,merged=len(merged.rows),combined=len(rows),
        orig_moore=cm,new_moore=moore,orig_mealy=ce,new_mealy=mealy,
        orig_bytes=4*len(merged.rows)*orig,product_bytes=4*len(rows)*len(cols),moore_bytes=4*moore*len(cols),
        compact_orig_bytes=4*ce*orig,compact_product_bytes=4*mealy*len(cols))
summary=defaultdict(Counter)
for file in sorted((args.novel/'external').glob('*-short-*.rules')):
    name,_,tier=file.stem.split('-')
    rules=file.read_text().splitlines()
    by=defaultdict(list)
    for i,r in enumerate(rules):
        for term in words(r):
            by[norm(term) if i%2 else term].append(i)
    raw={w.encode() for w,sub in by.items() if any(i%2==0 for i in sub)}
    folded={w.encode() for w,sub in by.items() if any(i%2==1 for i in sub)}
    if not folded_eligible([norm(w) for w in by]):continue
    merged=AC([(norm(w).encode(),w) for w in by])
    q=analyze(raw,folded,merged)
    summary['all']+=q;summary[tier]+=q
print('set',*q)
for name,row in sorted(summary.items()):print(name,*(row[k] for k in q))
