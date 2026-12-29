"""Compile-time proof storage and control shape for the staged mixed dictionaries."""
from structure import roots,opts,parse,fold,defaultdict,Counter,re
from itertools import chain
def costs(rules):
    facts,marks,signs=parse(rules)
    c=Counter(sets=1,facts=len(facts),rules=len(rules))
    rows=defaultdict(list)
    active=set()
    words=defaultdict(set)
    widths=[]
    for f,(raw,rank,alts) in enumerate(facts):
        classes=set()
        for w,guard in alts:
            rows[w].append((raw,guard,f,rank))
            classes.add(len(w.encode()))
        widths.append(len(classes))
        if signs[f]=={True}:
            c['vetoOnly']+=1
            continue
        c['widthSlots']+=len(classes)
        c['singleWidth']+=len(classes)==1
        c['counted']+=rank>1
    for idx,(p,n) in enumerate(marks):
        for f in p+n:words[f].add(idx//16)
        active.update(p)
        c['oneMap']+=all(widths[f]==1 for f in p)
        c['pair1']+=len(p)==2 and all(widths[f]==1 for f in p)
        c['countedRule']+=any(facts[f][1]>1 for f in p+n)
        c['wideRule']+=len(p)+len(n)>2
    c['rows']=len(rows)
    c['positive']=len(active)
    c['uniqueKeys']=len({w.translate(fold) for w in rows})
    masked=all(len(p)<=3 for p,n in marks) and all(len(v)<=8 for v in words.values())
    c['masks']=int(masked)
    c['blocks']=sum(len(v) for v in words.values())
    # All rank-two positive expressions in the staged files are single
    # positive terms. The last mask word is the head of the linked list.
    for f,(raw,rank,alts) in enumerate(facts):
        if rank!=2:continue
        c['rank2']+=1
        high=max(words[f])
        direct=any(p==[f] for p,v in marks[high*16:high*16+16])
        c['rank2Direct']+=masked and direct
        c['rank2Other']+=not direct
    for w,targets in rows.items():
        c['sinks']+=len(targets)
        c['singleSink']+=len(targets)==1
        c['guardSame']+=len({(raw,g) for raw,g,f,n in targets})==1
        c['oneThreshold']+=all(n==1 for raw,g,f,n in targets)
        c['ordinarySingle']+=len(targets)==1 and targets[0][3]==1
        c['oneBlock']+=len(set.union(*(words[f] for raw,g,f,n in targets)))==1
        c['oneUnconditional']+=len(targets)==1 and not targets[0][1]
        c['twoScope']+=len({raw for raw,g,f,n in targets})>1
        c['twoGuard']+=len({raw for raw,g,f,n in targets if g})>1
        c['multiRaw']+=sum(raw for raw,g,f,n in targets)>1
        c['many']+=len(targets)>2
    return c

totals=defaultdict(Counter)
for family,rel in roots.items():
    path=opts.scratch/rel/'external'
    for line in (path/'index.tsv').read_text().splitlines():
        name,kind,nd,nw=line.split('\t')
        if kind!='mixed' or not re.search(opts.only,name):continue
        lang,width,band=name.split('-',2)
        if family!='external' and width!='short':continue
        c=costs((path/(name+'.rules')).read_text().splitlines())
        totals[family]+=c
        if family=='rules':totals[band]+=c
        if family!='external':totals['ordinary']+=c
names='sets masks rules facts widthSlots vetoOnly counted positive singleWidth oneMap pair1 countedRule wideRule blocks rows uniqueKeys sinks singleSink guardSame oneThreshold ordinarySingle oneBlock oneUnconditional twoScope twoGuard multiRaw many rank2 rank2Direct rank2Other'.split()
print('family',*names)
for family,c in sorted(totals.items()):print(family,*(c[k] for k in names))
