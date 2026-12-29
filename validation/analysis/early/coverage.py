"""Bounded static sample of source-only witnesses. No matcher, builds or timings."""
import sys, csv, re
from pathlib import Path
from collections import Counter, defaultdict
here=Path(__file__).resolve().parent
top=here.parents[1]
sys.path.insert(0,str(top/'eleventh/structure'))
sys.argv=[sys.argv[0],'--repo',str(here/'base')]
from structure import roots, opts, parse, edges, partial_guard, fold, norm
assert all(v and v.translate(fold)==v for v in norm.values())
assert all(norm.get(chr(i),chr(i))==chr(i).lower() for i in range(128))
lower=str.maketrans({chr(i):chr(i+32) for i in range(65,91)})
with (top/'eleventh/structure/rows.tsv').open() as f:
 prior={r['name']:r for r in csv.DictReader(f,delimiter='\t')}
def scan(text,facts,rules,exact):
    # Include all occurrences. First qualifying veto-free rules can use
    # direct nominations or the existing deferred condition lookup.
    views={True:text,False:text.translate(fold if exact else lower)}
    ready=set();ends={};first={}
    for f,(raw,k,alts) in enumerate(facts):
        doc=views[raw];hits=[]
        for key,g in alts:
            if raw and not exact and key.translate(lower)!=key.translate(fold):continue
            i=doc.find(key)
            while i>=0:
                j=i+len(key)
                if not g: ok=True
                elif raw or exact: ok=partial_guard(doc,i,j,g)
                else:
                    ok=(not(g&1) or i==0 or not (edges[ord(text[i-1])]&2)) and (not(g&2) or j==len(text) or not (edges[ord(text[j])]&4))
                if ok:
                    hits.append(j)
                    first[f]=min(first.get(f,(i,j)),(i,j))
                i=doc.find(key,i+1)
        if len(hits)>=k:
            ready.add(f)
            ends[f]=sorted(hits)[k-1]
    win=set()
    for i,(pos,neg) in enumerate(rules):
        if all(f in ready for f in pos) and not any(f in ready for f in neg):win.add(i)
    return win,ends,first
totals=defaultdict(Counter)
records={}
for family,rel in roots.items():
    path=opts.scratch/rel/'external'
    for line in (path/'index.tsv').read_text().splitlines():
        name,kind,nd,nw=line.split('\t')
        if kind!='mixed':continue
        lang,width,band=name.split('-',2)
        if width=='long' or (family=='external' and width in ('pyo','jni')):continue
        stats=prior[name];folded=int(stats['foldOK']);remap=int(stats['remap'])
        family_key=family if family!='external' else 'software'
        cols=[(family_key,width if family!='external' else 'short'),('ordinary',width) if family!='external' else ('all software','short')]
        if family=='case':cols.append((band,width))
        for key in cols:totals[key].update(groups=1,fold=folded)
        if not folded:continue
        facts,rules,_=parse((path/(name+'.rules')).read_text().splitlines())
        assert all(len(p)<=2 for p,v in rules)
        assert all(len({facts[f][0] for f in p+v})==1 for p,v in rules)
        assert all(key.translate(fold)==key for raw,k,alts in facts if not raw for key,g in alts)
        docs=(path/(name+'.docs')).read_text().split('\n')[:int(nd)]
        count=min(8,len(docs));rows=[docs[len(docs)*(2*i+1)//(2*count)] for i in range(count)]
        early_plan=any(not veto for p,veto in rules)
        endpoints=Counter()
        for _,_,alts in facts:
            for k,g in alts:endpoints[k]+=1
        fan=Counter()
        for p,v in rules:
            for f in p+v:
                for k,g in facts[f][2]:fan[k]+=1
        guards={raw for raw,n,alts in facts if len(alts)>1 or any(g for w,g in alts)}
        non_direct={facts[p[0]][0] for p,v in rules if len(p)>1 or v or facts[p[0]][1]>1 or any(g for w,g in facts[p[0]][2])}
        prefer=max(fan.values())<4 or (max(endpoints.values())<8 and len(guards)==2)
        joined=prefer and (remap or bool(guards)) and len(non_direct)==2
        assert not remap or max(Counter(w.translate(fold) for w in endpoints).values())<8
        c=Counter(remappedSets=remap,earlySets=int(early_plan),joinedSets=int(joined))
        for text in rows:
            b=len(text.encode())
            c['rows']+=1
            if b>512:continue
            approx,ends,first=scan(text,facts,rules,False)
            exact,_,_=scan(text,facts,rules,True)
            dirty=text.translate(fold)!=text.translate(lower)
            sure={i for i in approx if not rules[i][1]}
            assert sure <= exact
            if not dirty:assert approx==exact
            early=min((max(ends[f] for f in rules[i][0]) for i in sure),default=len(text))
            second=remap and b>128
            rawwin=any(facts[rules[i][0][0]][0] for i in exact)
            if second:
                c.update(rawSplit=1,rawOnly=int(rawwin),avoidSecond=int(not rawwin and (sure or not dirty)))
            if not early_plan or not joined or second:continue
            # Earliest direct positive is sufficient only on a checked clean source.
            candidates=[(*first[f],rid) for rid,(pos,neg) in enumerate(rules) for f in pos if f in first]
            front=False
            if candidates and not dirty:
                rid=min(candidates)[2]
                pos,veto=rules[rid]
                front=not veto and len(pos)==1 and facts[pos[0]][1]==1
                if front:assert rid in exact
            c.update(firstDirect=int(front),frontierBlocked=int(not front and bool(exact)))
            c.update(eligible=1,totalBytes=b,earlyBytes=len(text[:early].encode()),proof=bool(sure),edits=dirty,skipEdited=bool(sure and dirty),
                confirmed=int(not sure and not dirty),fallback=int(not sure and dirty),fallbackBytes=b*int(not sure and dirty),
                first=bool(exact),vetoWait=int(bool(approx) and not sure),simpleFirst=int(any(len(rules[i][0])==1 and facts[rules[i][0][0]][1]==1 for i in sure)))
        for key in cols:totals[key]+=c
        records[name]=c
names='groups fold remappedSets earlySets joinedSets rows eligible proof confirmed fallback edits skipEdited first firstDirect frontierBlocked simpleFirst vetoWait rawSplit rawOnly avoidSecond totalBytes earlyBytes fallbackBytes'.split()
print('family width',*names)
for (family,width),c in sorted(totals.items()):print(family,width,*(c[k] for k in names))
with (here/'coverage.tsv').open('w') as f:
    print('name',*names[2:],sep='\t',file=f)
    for name,c in sorted(records.items()):print(name,*(c[k] for k in names[2:]),sep='\t',file=f)
