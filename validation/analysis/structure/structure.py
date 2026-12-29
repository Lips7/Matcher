"""Offline topology, proof routes and activation for archived mixed expressions."""
import argparse, csv, re
from collections import Counter,defaultdict
from pathlib import Path
from hashlib import sha256
from itertools import chain

ROOT=Path('/workspace/scratch')
HERE=Path(__file__).resolve().parent
REPO=HERE/'../views/trial'
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--repo',type=Path,default=REPO)
parser.add_argument('--scratch',type=Path,default=ROOT)
parser.add_argument('--stride',type=int,default=8)
parser.add_argument('--only',default='.*')
parser.add_argument('--rows',default=None)
opts=parser.parse_args()
maps=opts.repo/'matcher_rs/process_map'
norm=dict(s.split('\t',1) for s in (maps/'NORMALIZE.txt').read_text().splitlines())
fold=str.maketrans(norm)
assert min(len(v) for v in norm.values())>=1
edges=(opts.scratch/'ongoing/ninth/adjacent/cached/debug/build/matcher_rs/3fc3713ddf251334/out/word_edges.bin').read_bytes()
assert sha256(edges).hexdigest()=='85de17475c33c1722f69abbfd39b22fdce76a0be2621544bf4c518962acb8e71'
def word(ch):return edges[ord(ch)]&1
def partial_guard(doc,i,j,g):
    return (not(g&1) or i==0 or not word(doc[i-1])) and (not(g&2) or j==len(doc) or not word(doc[j]))

def guard(doc,i,j):
    return (i==0 or not word(doc[i-1])) and (j==len(doc) or not word(doc[j]))

roots={'case':'continuum/unstable/novel','langs':'continuum/unstable/language',
       'natural':'rethink/mine/compounds','rules':'horizon/scope-log/ordinary',
       'west':'flow/data','confirm':'flow/confirm-log/work/data','hold':'horizon/hold/data',
       'external':'ongoing/tenth/held/data'}

def parse(lines):
    # Grammar of these staged files only. Rule scope alternates raw and normalized.
    facts={}
    rules=[]
    signs=defaultdict(set)
    for i,line in enumerate(lines):
        raw=i%2==0
        positive=[];veto=[]
        for marker,part in re.findall(r'(^|[&~])([^&~]+)',line):
            count=2 if part.endswith('{2,}') else 1
            alts=set()
            for tok in part.removesuffix('{2,}').split('|'):
                g=tok.startswith(r'\b')
                if g:
                    assert tok.endswith(r'\b')
                    tok=tok[2:-2]
                assert tok and not any(c in tok for c in '{}\\')
                if not raw:tok=tok.translate(fold)
                if g: g=word(tok[0]) | (2*word(tok[-1]))
                alts.add((tok,g))
            key=(raw,count,tuple(sorted(alts)))
            f=facts.setdefault(key,len(facts))
            (positive if marker!='~' else veto).append(f)
            signs[f].add(marker=='~')
        assert positive
        rules.append((positive,veto))
    return list(facts),rules,signs

def observe(lines,documents):
    facts,rules,signs=parse(lines)
    words=defaultdict(list)
    fan=Counter()
    for f,(raw,count,alts) in enumerate(facts):
        for token,g in alts:
            words[token].append((f,raw,count,g))
    for p,v in rules:
        for f in p+v:
            for token,_ in facts[f][2]:fan[token]+=1
    scales=[max(fan[w] for w,g in alts) for _,_,alts in facts]
    nominated=defaultdict(list)
    jobs=defaultdict(list)
    for rid,(p,v) in enumerate(rules):
        seed=min(p,key=lambda f: (scales[f],facts[f][2]))
        nominated[seed].append(rid)
        for f in p+v:jobs[f].append(rid)
    terms=list(words)
    keys={w:w.translate(fold) for w in words}
    foldOK=(len(keys)>=4 and all(re.search('[a-z]',k) and not re.search('[A-Z]',k) for k in keys.values())
            and (len(keys)>64 or sum(len(k.encode()) for k in keys.values())<=512)
            and len({k[0] for k in keys.values() if k[0].isascii()})>=4)
    masks=all(len(p)<=3 for p,v in rules) and all(len({i//16 for i in r})<=8 for r in jobs.values())
    acc=Counter(sets=1,foldOK=int(foldOK),remap=int(any(w!=k for w,k in keys.items())),masks=int(masks),
                rules=len(rules),facts=len(facts),words=len(terms),keys=len(set(keys.values())),
                singleton=sum(len(p)==1 and not v for p,v in rules),conjoin=sum(len(p)>1 for p,v in rules),
                vetoed=sum(bool(v) for p,v in rules),counted=sum(n>1 for raw,n,a in facts),
                shared=sum(len(rr)>1 for rr in jobs.values()),sharedSign=sum(len(v)>1 for v in signs.values()),
                multi=sum(len(a)>1 for raw,n,a in facts),guarded=sum(any(g for w,g in a) for raw,n,a in facts),
                repeatOR=sum(n>1 and len(a)>1 for raw,n,a in facts),seeds=len(nominated),
                onlyVeto=sum(v=={True} for v in signs.values()),multiSink=sum(len(v)>1 for v in words.values()),
                stableOr=sum(len(a)>1 and len({len(w.translate(fold).encode()) for w,g in a})==1 for raw,n,a in facts))
    for text in documents:
        doc=text.translate(fold)
        starts=[];ends=[]
        for i,c in enumerate(text):
            n=len(norm.get(c,c))
            starts.extend([i]*n);ends.extend([i+1]*n)
        acc['docs']+=1
        # Upper bound on benefit of the existing retirement gate for a byte DFA.
        retire=len(text.encode())>=4096 or (foldOK and acc['counted'] and len(text.encode())>=384)
        accepted=defaultdict(list)
        events=[]
        for w in words:
            key=keys[w]
            i=doc.find(key)
            while i>=0:
                j=i+len(key)
                events.append((j,i,w))
                i=doc.find(key,i+1)
        retired=set()
        local=Counter()
        for j,i,w in sorted(events):
            acc['hits']+=1
            if w in retired:
                acc['skipped']+=1
                continue
            acc['live']+=1
            si,ej=starts[i],ends[j-1]
            targets=words[w]
            ok=True
            fired=[]
            raw_ok=text[si:ej]==w
            gOK=guard(doc,i,j)
            rawG=guard(text,si,ej)
            acc['activeRows']+=len(targets)
            acc['oneSinkHits']+=len(targets)==1
            acc['twoSinkHits']+=len(targets)==2
            acc['manySinkHits']+=len(targets)>2
            acc['dualHits']+=len({raw for f,raw,n,g in targets})>1
            acc['simpleHits']+=all(n==1 and not g for f,raw,n,g in targets)
            acc['mapNow']+=any(raw for f,raw,n,g in targets)
            for f,raw,n,g in targets:
                acc['rawChecks']+=raw
                if raw and not raw_ok:
                    acc['badRaw']+=1;ok=False;continue
                if g:
                    acc['edgeChecks']+=1
                    if not ((rawG if raw else gOK) or g!=3 and partial_guard(text if raw else doc,si if raw else i,ej if raw else j,g)):
                        acc['badEdge']+=1;ok=False;continue
                accepted[f].append((si,ej,i,j))
                local[f]+=1
                acc['approved']+=1
                acc['countVisits']+=n>1
                acc['vetoVisits']+=signs[f]=={True}
                if n>1 and local[f]!=n:ok=False
                else:fired.append(f)
            if retire and ok:retired.add(w)
            if masks and fired:
                # Ignore the existing separate one-time gate on cross-block postings for this bound.
                acc['oldOR']+=sum(len({r//16 for r in jobs[f]}) for f in fired)
                acc['newOR']+=len({r//16 for f in fired for r in jobs[f]})
        acc['touched']+=len(accepted)
        ready={f for f,hits in accepted.items() if len(hits)>=facts[f][1]}
        acc['true']+=len(ready)
        acc['firstWrites']+=sum(False in signs[f] for f in accepted)
        acc['secondWrites']+=sum(False in signs[f] and facts[f][1]>1 for f in ready)
        acc['vetoOnlyHits']+=sum(signs[f]=={True} for f in accepted)
        nominees=[r for f in ready for r in nominated.get(f,())]
        acc['nominees']+=len(nominees)
        winners={r for r in nominees if all(f in ready for f in rules[r][0]) and not any(f in ready for f in rules[r][1])}
        acc['winners']+=len(winners)
        acc['none']+=not winners
        acc['winningFacts']+=len({f for r in winners for f in rules[r][0]})
        acc['seedHits']+=sum(f in nominated for f in ready)
        acc['triggerMiss']+=not nominees
        acc['unneeded']+=sum(len(h) for f,h in accepted.items() if all(r not in winners for r in jobs[f]))
    return acc

if __name__=="__main__":
    totals=defaultdict(Counter)
    rows={}
    for family,rel in roots.items():
        path=opts.scratch/rel/'external'
        for line in (path/'index.tsv').read_text().splitlines():
            name,kind,nd,nw=line.split('\t')
            if kind!='mixed' or not re.search(opts.only,name):continue
            lang,width,band=name.split('-',2)
            rules=(path/(name+'.rules')).read_text().splitlines()
            docs=(path/(name+'.docs')).read_text().rstrip('\n').split('\n')
            assert len(docs)==int(nd) and len(rules)==int(nw)
            c=observe(rules,docs if family=='external' else docs[::opts.stride])
            rows[name]=c
            if opts.rows and len(rows)%20==0:
                print(name,len(rows),file=__import__('sys').stderr,flush=True)
            totals[family,width]+=c
            if family=='case' and c['foldOK']:totals['casefold',width]+=c
            if family=='rules':totals[band,width]+=c
            if family!='external':totals['ordinary',width]+=c
    if opts.rows:
        with open(opts.rows,'w') as out:
            names=sorted({k for c in rows.values() for k in c})
            print('name',*names,file=out,sep='\t')
            for n,c in rows.items():print(n,*(c[k] for k in names),file=out,sep='\t')
    for head in ('sets foldOK remap masks rules facts words keys singleton conjoin vetoed counted shared sharedSign multi guarded repeatOR seeds onlyVeto multiSink stableOr',
                 'docs hits skipped live activeRows rawChecks badRaw edgeChecks badEdge approved countVisits vetoVisits oldOR newOR touched true nominees winners none winningFacts seedHits triggerMiss unneeded oneSinkHits twoSinkHits manySinkHits dualHits simpleHits mapNow firstWrites secondWrites vetoOnlyHits'):
        print('family width',head)
        for (family,width),c in sorted(totals.items()):print(family,width,*(c[k] for k in head.split()))
