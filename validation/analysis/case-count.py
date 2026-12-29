"""Offline DFA reachability and input analysis for the archived case-variety fixtures."""
from collections import Counter,defaultdict,deque
from case_model import AC,find_key,folded_eligible,inputs,words
args,m,norm=inputs(__doc__)
def reachable(raw,folded,merged):
    a=AC([(w,w) for w in raw]);b=AC([(w,w) for w in folded])
    cols=sorted({(c if c in a.letters else 0,find_key(c) if find_key(c) in b.letters else 0) for c in range(256)})
    a.complete([x for x,_ in cols]);b.complete([y for _,y in cols])
    seen={(0,0)};todo=deque(seen);accept=Counter()
    while todo:
        x,y=todo.popleft()
        if a.out[x] or b.out[y]:
            chain=tuple(sorted([(len(k),k,0) for k in a.out[x]]+[(len(k),k,1) for k in b.out[y]],reverse=True))
            for i in range(len(chain)):accept[chain[i:]]+=1
        for t in zip(a.rows[x],b.rows[y]):
            if t not in seen:seen.add(t);todo.append(t)
    return Counter(sets=1,rows=len(merged.order),product=len(seen),size=4*len(merged.order)*(len(merged.letters)+1),
            product_bytes=4*len(seen)*len(cols),links=len(raw)+len(folded),product_links=len(accept))
base=args.novel/'external';footprint=defaultdict(Counter);measure=defaultdict(Counter)
print('dictionary remapped folded patterns rows product size product_bytes independent_links product_links')
for file in sorted(base.glob('*-short-*.rules')):
    code,_,number=file.stem.split('-')
    rules=file.read_text().splitlines()
    by=defaultdict(list)
    for i,r in enumerate(rules):
        for term in words(r):
            by[norm(term) if i%2 else term].append(i)
    raw={w.encode() for w,sub in by.items() if any(i%2==0 for i in sub)}
    folded={w.encode() for w,sub in by.items() if any(i%2==1 for i in sub)}
    remap=any(norm(w.decode())!=w.decode() for w in raw)
    aliases=[norm(w) for w in by]
    active=folded_eligible(aliases)
    if not active:
        print(f'{code}-{number}',int(remap),0,len(aliases),'-');continue
    assert all(len(w)<=64 for w in raw) and all(norm(w.decode()).encode()==w for w in folded)
    merged=AC([(norm(w).encode(),(w.encode(),len(norm(w).encode()),tuple(sub))) for w,sub in by.items()])
    shape=reachable(raw,folded,merged)
    assert shape['size']<=10*1024*1024
    print(f'{code}-{number}',int(remap),1,len(aliases),*(shape[k] for k in ['rows','product','size','product_bytes','links','product_links']))
    for label in ('all',number,'remap' if remap else 'stable'):footprint[label]+=shape
    for band in ['short','medium','long']:
        case=file.stem.replace('-short-',f'-{band}-')
        assert (base/(case+'.rules')).read_text().splitlines()==rules
        rows=(base/(case+'.docs')).read_text().splitlines()
        q=Counter(sets=1)
        for row in rows:
            source=row.encode();n=len(source);borrowed=not any(not c.isascii() and c in m for c in row)
            q.update(rows=1,bytes=n,borrowed=int(borrowed),nonretire=int(n<4096))
            if not (borrowed and n<4096):continue
            q.update(admitted=1,admitted_bytes=n,witness=int(n<=128 if remap else n<256),prefrontier=int(n<1024))
            for end,(word,size,subscribers) in merged.events(source.lower()):
                actual=source[end-size:end];exact=actual==word
                has_raw=any(i%2==0 for i in subscribers)
                has_fold=any(i%2==1 for i in subscribers)
                q['reports']+=1
                q['raw_checks']+=has_raw
                q['raw_failed']+=has_raw and not exact
                q['changed_raw']+=has_raw and norm(word.decode()).encode()!=word
                q['short_raw']+=has_raw and size<=8
                q['both']+=has_raw and has_fold
                q['discarded']+=not has_fold and not exact
                q['targets']+=len(subscribers)
                q['guards']+=sum(i//2%4==0 for i in subscribers)
                q['counted']+=sum(i//2%4==3 for i in subscribers)
        for label in ('all',band,number,'remap' if remap else 'stable',code,'active' if q['admitted'] else 'inactive'):measure[label]+=q
def table(rows,fields):
    print('name',*fields)
    for name,q in sorted(rows.items()):print(name,*(q[k] for k in fields))
table(footprint,'sets rows product size product_bytes links product_links'.split())
table(measure,'sets rows bytes borrowed nonretire admitted admitted_bytes witness prefrontier reports raw_checks raw_failed changed_raw short_raw both discarded targets guards counted'.split())
