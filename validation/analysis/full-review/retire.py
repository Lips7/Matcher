"""Static comparison of the two delivery modes of stable scalar labels."""
import csv,sys
from pathlib import Path
from collections import Counter, defaultdict
here=Path(__file__).resolve().parent
data=Path('/workspace/scratch/rethink/mine/compounds/external')
sys.path.insert(0,str(here.parents[1]/'eleventh/structure'))
sys.argv += ['--repo',str(here.parent/'full13')]
import structure as topo
methods=defaultdict(Counter)
def replay(events,subscribers,retire,raw,folded,map_start):
    c=Counter();counter=Counter();ends={};first={};done=set()
    for j,i,w in events:
        if retire and w in done:
            c['skipped']+=1
            continue
        c['live']+=1;complete=retire
        for f,r,n,g in subscribers[w]:
            c['checks']+=1
            if g:
                c['guards']+=1
                ok=topo.partial_guard(raw,i,j,g) if r else topo.partial_guard(folded,map_start[i],map_start[j],g)
                if not ok:complete=False;continue
            c['approved']+=1
            edge=(i,j)
            if f not in first or edge<first[f]:first[f]=edge
            if n==1:
                ends[f]=min(j,ends.get(f,j))
            else:
                c['countedVisits']+=1
                crossed=False
                if counter[f]<n:
                    counter[f]+=1
                    if counter[f]==n:
                        crossed=True;ends[f]=j
                if not crossed:complete=False
        if complete:done.add(w)
    c['marked']=len(done)
    return c,(counter,ends,first)
with (here.parents[1]/'diagnosis/notes/final-activation.txt').open() as f:
    registry=list(csv.DictReader(f,delimiter=' '))
for info in registry:
    if info['plan']!='stable' or info['index']!='leads':continue
    name=info['case'].replace('-medium-','-long-')
    lang,_,tier=name.split('-')
    docs=(data/(name+'.docs')).read_text().splitlines()
    rules=(data/(name+'.rules')).read_text().splitlines()
    facts,recipe,signs=topo.parse(rules)
    assert any(not veto for pos,veto in recipe)
    subs=defaultdict(list)
    for f,(raw,n,alts) in enumerate(facts):
        for w,g in alts:
            assert w==w.translate(topo.fold)
            subs[w].append((f,raw,n,g))
    chars=set(''.join(subs))
    acc=Counter(docs=len(docs))
    for text in docs:
        assert len(text.encode())>=4096
        folded=text.translate(topo.fold)
        offsets=[0]
        for char in text:
            out=topo.norm.get(char,char)
            if char in topo.norm:
                assert out and chars.isdisjoint(out) and ord(char)<65536
            offsets.append(offsets[-1]+len(out))
        events=[]
        for word in subs:
            i=text.find(word)
            while i!=-1:
                events.append((i+len(word),i,word))
                i=text.find(word,i+1)
        events.sort()
        older,old=replay(events,subs,False,text,folded,offsets)
        newer,new=replay(events,subs,True,text,folded,offsets)
        assert old==new # saturated counts, threshold end, anchor for every fact
        acc.update(size=len(text.encode()),uniqueDocs=int(bool(newer['skipped'])),events=len(events))
        for prefix,metrics in [('full',newer),('simple',older)]:
            acc.update({prefix+k:v for k,v in metrics.items()})
    for k in (lang,lang+'-'+tier[:4],tier[:4],tier,'all'):
        methods[k].update(acc)
print('group docs bytes outputs marked docsWithSkips skipped skipped% checks full-v-simple guards full-v-simple approved full-v-simple countedVisits full-v-simple')
for k,c in sorted(methods.items()):
    print(k,*(c[x] for x in ('docs','size','events','fullmarked','uniqueDocs','fullskipped')),f"{c['fullskipped']/max(1,c['events']):.2%}",*(f"{c['full'+m]}->{c['simple'+m]}" for m in ('checks','guards','approved','countedVisits')))
