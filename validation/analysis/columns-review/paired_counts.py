"""Offline paired validation data. Never launches a native worker or a timer."""
from pathlib import Path
import csv, re, random, sys, hashlib
from collections import defaultdict, Counter
from statistics import mean
from math import log1p, expm1

root=Path(__file__).resolve().parent
old=root.parents[1]/'eleventh'
sys.path.insert(0,str(old/'structure'))
assert len(sys.argv)==1
sys.argv += ['--repo',str(root.parents[1]/'main/columns12')]
import structure as topo
target=root/'counted/data/external'
target.mkdir(parents=True,exist_ok=True)
plans=target.parents[1]/'plans'
plans.mkdir(exist_ok=True)
sources={'books':old/'books/fixed/data/external','vocab':root.parent/'vocabulary/prepared/data/external'}
with (old/'stream-review/routes.tsv').open() as f:
    routes={r['name']:r for r in csv.DictReader(f,delimiter='\t')}
with (root/'detail.tsv').open() as f:
    results=defaultdict(list)
    for r in csv.DictReader(f,delimiter='\t'):
        if r['mode'] in ('single','batch') and not r['panel'].startswith('unseen'):
            results[r['fixture'],r['mode']].append(float(r['CPU']))
apis=['match_ids_into','find_all_into','batch_match_ids','batch_find_all']
early=['is_match','find','batch_is_match','batch_find']
rng=random.Random(0x0cdf6f4f)
panels=defaultdict(list)
index=[]
rows={}
def counters(lines,docs):
    # This pass conditions retirement on the ordinary complete, non-Quads byte-DFA route.
    # It excludes end-of-query early stops, models a fully borrowed/projected scan.
    facts,rules,signs=topo.parse(lines)
    words=defaultdict(list)
    for f,(raw,count,alts) in enumerate(facts):
        for token,g in alts:words[token].append((f,raw,count,g))
    keys={word:word.translate(topo.fold) for word in words}
    counted=any(n!=1 for _,n,_ in facts)
    r=Counter(words=len(words),keys=len(set(keys.values())),remap=int(any(w!=k for w,k in keys.items())),docs=len(docs))
    for doc in docs:
        view=doc.translate(topo.fold)
        starts=[]
        for i,c in enumerate(doc):
            starts.extend([i]*len(topo.norm.get(c,c)))
        assert len(starts)==len(view)
        hits=[]
        for w,k in keys.items():
            i=view.find(k)
            while i>=0:
                hits.append((i+len(k),i,w))
                i=view.find(k,i+1)
        r['endpoints']+=len({j for j,i,w in hits})
        r['outputs']+=len(hits)
        r['projected']+=len(view.encode())
        r['zero']+=int(not hits)
        nbytes=len(doc.encode())
        retire=nbytes>=4096 or counted and nbytes>=384
        r['retireDocs']+=int(retire)
        retired=set(); counts=Counter()
        for j,i,w in sorted(hits):
            if w in retired:
                r['skipped']+=1
                continue
            r['live']+=1
            s,e=starts[i],starts[j-1]+1
            ok=True
            for f,raw,threshold,guard in words[w]:
                r['checks']+=1
                if raw:
                    r['raw']+=1
                    if doc[s:e]!=w:
                        r['mismatch']+=1;ok=False;continue
                if guard:
                    r['guards']+=1
                    if not topo.partial_guard(doc if raw else view,s if raw else i,e if raw else j,guard):
                        r['rejected']+=1;ok=False;continue
                r['approved']+=1
                r['countedVisits']+=int(threshold>1)
                r['vetoVisits']+=int(signs[f]=={True})
                counts[f]+=1
                if threshold>1 and counts[f]!=threshold:ok=False
            if retire and ok:retired.add(w)
        ready={f for f,n in counts.items() if n>=facts[f][1]}
        r['facts']+=len(ready)
        wins=sum(all(f in ready for f in pos) and not any(f in ready for f in neg) for pos,neg in rules)
        r['wins']+=wins;r['some']+=int(wins>0)
    assert r['outputs']==r['live']+r['skipped']
    # Verify lexical traces and rule results independently against the earlier replay.
    ref=topo.observe(lines,docs)
    assert (r['outputs'],r['wins'],r['some'])==(ref['hits'],ref['winners'],len(docs)-ref['none'])
    return r,sorted(keys.items())
def counted(rule):
    assert rule and not any(x in rule for x in '{}|')
    chunks=re.findall(r'(^|[&~])([^&~]+)',rule)
    assert len(chunks)==2 and chunks[0][0]=='' and chunks[1][0] in ('~','&')
    return ''.join(op+term+('' if op=='~' else '{2,}') for op,term in chunks)
def docs_rules(path,name,nd,nr):
    source=(path/f'{name}.docs').read_bytes()
    docs=source.decode().rstrip('\n').split('\n')
    rules=(path/f'{name}.rules').read_text().splitlines()
    assert len(docs)==int(nd) and len(rules)==int(nr)
    return source,docs,rules
for group,path in sources.items():
    for line in (path/'index.tsv').read_text().splitlines():
        name,kind,nd,nr=line.split('\t')
        assert kind=='mixed'
        source,docs,raw=docs_rules(path,name,nd,nr)
        _,lang,size,scale=name.split('-')
        orig=None
        for treatment,rules in [('orig',raw),('two',[counted(r) for r in raw])]:
            label=treatment+'-'+name
            cnt,keys=counters(rules,docs)
            if orig is None:orig=cnt,keys
            else:
                assert keys==orig[1]
                assert all(cnt[k]==orig[0][k] for k in ('projected','endpoints','outputs','remap','zero'))
                assert cnt['wins']<=orig[0]['wins']
            (target/f'{label}.docs').write_bytes(source)
            (target/f'{label}.rules').write_text('\n'.join(rules)+'\n')
            index.append(f'{label}\tmixed\t{nd}\t{nr}\n')
            rows[(group,size,treatment,name)]=cnt
            for api in apis:
                panels[lang].append(f'external/{label}/{api}')
            for api in early:
                panels['early-'+lang].append(f'external/{label}/{api}')
assert len(index)==108
(target/'index.tsv').write_text(''.join(index))
for panel,cells in panels.items():
    assert len(set(cells))==len(cells)==144
    rng.shuffle(cells)
    (plans/f'{panel}.txt').write_text('\n'.join(cells)+'\n')
# Existing non-case, non-software mixed tasks. Keep all classified positive-exposure shapes.
for family in ('langs','natural','rules'):
    path=topo.ROOT/topo.roots[family]/'external'
    for line in (path/'index.tsv').read_text().splitlines():
        name,kind,nd,nr=line.split('\t')
        if kind!='mixed' or not int(routes[name]['admit']):continue
        source,docs,rules=docs_rules(path,name,nd,nr)
        cnt,keys=counters(rules,docs)
        cnt.update(eligible=int(routes[name]['admit']),eligibleBytes=int(routes[name]['bytes']))
        rows[(family,name.split('-')[1],'orig',name)]=cnt
assert len(rows)==142
fields=sorted(set().union(*(r.keys() for r in rows.values())))
with (root/'dispatch.tsv').open('w') as out:
    print('family','width','treatment','name',*fields,'single','batch',sep='\t',file=out)
    groups=defaultdict(list)
    for key,r in sorted(rows.items()):
        vals=[]
        for mode in ('single','batch'):
            if key[2]=='two':vals.append('NA');continue
            rates=results[key[3],mode]
            assert len(rates)==2
            vals.append(round(100*expm1(mean(log1p(x/100) for x in rates)),3))
        print(*key,*(r[f] for f in fields),*vals,sep='\t',file=out)
        groups[key[:3]].append((r,vals))
print('family size treatment fixtures docs endpoints outputs live checks raw guards approved countedVisits vetoVisits wins gCPU(single/batch)')
for key,group in sorted(groups.items()):
    r=sum((x for x,v in group),Counter())
    rates=['NA' if key[2]!='orig' else f'{100*expm1(mean(log1p(v[i]/100) for x,v in group)):+.2f}%' for i in range(2)]
    print(*key,len(group),*(r[f] for f in 'docs endpoints outputs live checks raw guards approved countedVisits vetoVisits wins'.split()),*rates)
for k in sources:
    total=sum((x for key,x in rows.items() if key[0]==k and key[2]=='orig'),Counter())
    print(k,total['wins'],'winners,',total['some'],'nonempty rows')
with (root/'counted/checksums.sha256').open('w') as out:
    for f in sorted(list(target.glob('*'))+list(plans.glob('*'))):
        print(hashlib.sha256(f.read_bytes()).hexdigest(), ' '+str(f.relative_to(root)),file=out)
