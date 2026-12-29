#!/usr/bin/env python3
"""Model the normalization barrier only, offline no matcher. Run from any directory."""
from pathlib import Path
from collections import Counter, defaultdict
from functools import cache
import re
SCR=Path('/workspace/scratch')
REPO=Path('/workspace/Matcher')
normal=dict(s.split('\t',1) for s in (REPO/'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if s)
KEYS={k.encode() for k in normal if not k.isascii()}
FOLD={k.encode() for k,v in normal.items() if not v.isascii()}
assert FOLD<=KEYS
PANELS=[
 ('natural','rethink/mine/compounds'),('ordinary','horizon/scope-log/ordinary'),
 ('novel','continuum/unstable/novel'),('languages','continuum/unstable/language'),
 ('real','rethink/third/data'),('ud','horizon/results/prefix/data'),
 ('visits','continuum/main/unseen/data'),('vocab','continuum/main/vocab'),
 ('alternate','rethink/mine/data'),('fresh','flow/data')]
def normalized(s):
    return ''.join(normal.get(c,c) for c in s)
def gate(scope,rules):
    if scope!='mixed':return 'literal'
    terms=Counter();raw=set();unstable=False; forbidden=False
    for i,rule in enumerate(rules):
        if i%2 and '\\b' in rule:forbidden=True
        for segment in re.split('[&~]',rule):
            t=re.sub(r'\{[0-9,]+\}$','',segment)
            for alt in t.split('|'):
                w=alt.removeprefix(r'\b').removesuffix(r'\b')
                if not w or '\\' in w or '{' in w or '}' in w:return 'unknown'
                if i%2:w=normalized(w)
                elif w!=normalized(w):unstable=True
                terms[w]+=1
    if unstable:return 'unstable'
    if forbidden or any(w!=normalized(w) or any(c.isascii() for c in w) for w in terms):return 'other'
    return 'barrier'
def classifier(keys):
    # 64 successor values indexed by low six bits.
    cols=[0]*64
    pairs={(b[0],b[1]&63) for b in keys}
    for first,second in pairs:
        cols[second]|=1<<(first&63)
    groups=[([i],v) for i,v in enumerate(cols)]
    while len(groups)>8:
        score=lambda i,j:((groups[i][1]&~groups[j][1]).bit_count()*len(groups[j][0])+
                          (groups[j][1]&~groups[i][1]).bit_count()*len(groups[i][0]))
        error,i,j=min((score(i,j),i,j) for i in range(len(groups)) for j in range(i+1,len(groups)))
        y=groups.pop(j);x=groups[i]
        groups[i]=(x[0]+y[0],x[1]|y[1])
    merged={(192+lead,b) for g,m in groups for b in g for lead in range(64) if m&(1<<lead)}
    coarse={(a,x) for a,b in pairs for x in range(b&56,(b&56)+8)}
    assert pairs<=merged and pairs<=coarse
    print('classes',len(keys),'exact',len(pairs),'coarse',len(coarse),'merged',len(merged),'E3 successors', sorted(x for a,x in merged if a==0xe3))
    return coarse,merged,pairs
classes={'FOLD':classifier(FOLD),'KEYS':classifier(KEYS)}
@cache
def estimate(text,mode):
    data=text.encode(); keys=FOLD if mode=='FOLD' else KEYS
    cells={}; changes=[]; cursor=0
    for c in text:
        b=c.encode();cells[cursor]=b
        if b in keys:changes.append(cursor)
        cursor+=len(b)
    goal=min(changes,default=len(data))
    q=Counter(docs=1,bytes=len(data),edits=int(bool(changes)))
    for i,kind in enumerate(('base','merged','oracle')):
        accepted=classes[mode][i]
        base=0; probes=0
        if len(data)>=128:
            while base+65<=len(data):
                candidates=[x for x in range(base,base+64) if (data[x],data[x+1]&63) in accepted]
                if len(candidates)>8:break
                probes+=sum(x<=goal for x in candidates)
                if goal<base+64:
                    base=len(data)
                    break
                base+=64
        q[kind+'checks']=probes
        q[kind+'scalar']=sum(base<=j<=goal for j in cells)
        if i:continue
        # Simulate the old sparse word loop before any scalar suffix.
        cursor=next((j for j in cells if j>=base),len(data))
        enabled=False
        while cursor+8<=len(data):
            leaders=[j for j in range(cursor,cursor+8) if data[j]>=192]
            if len(leaders)>1:
                enabled=any(data[j]>>4==14 for j in leaders)
                break
            if leaders and leaders[0]==goal:
                cursor=len(data);break
            cursor+=8
        cursor=next((j for j in cells if j>=cursor),len(data))
        q['tail']=sum(cursor<=j<=goal for j in cells)
        if cursor+9<=len(data) and cursor<=goal:q['attempt']=1
        if enabled:q['dispatch']=1
        first=True
        while cursor+9<=len(data) and cursor<=goal:
            q['branch']+=1
            if enabled:q['actualChecks']+=1
            if all(data[cursor+x]>>4==14 for x in (0,3,6)):
                q['triple']+=3
                if first:q['initial']+=3
                if enabled and cursor+9<=goal:q['skip']+=3
                if cursor+9>goal:
                    q['trigger']+=1;break
                cursor+=9
            else:
                first=False
                cursor+=len(cells[cursor])
    return q
def row(name,r):
    print(name,*(r[f] for f in ('docs','bytes','edits','basechecks','basescalar','mergedchecks','mergedscalar','oraclechecks','oraclescalar','tail','attempt','initial','branch','triple','trigger','dispatch','actualChecks','skip')))
if __name__=='__main__':
    print('panel-group docs bytes editDocs oldCk oldAfterVBMI mergedCk mergedAfterVBMI exactPairCk exactPairAfterVBMI oldTailChars initialTestDocs tripleCharsFirst checksToRestart tripleCharsRestart tripleContainsKey dispatchDocs actualChecks actualSkippedChars')
    group=defaultdict(Counter)
    overall=Counter()
    seen=set()
    for panel,base in PANELS:
        folder=SCR/base/'external'; gates=Counter(); local=set(); summaries=defaultdict(Counter)
        for line in (folder/'index.tsv').read_text().splitlines():
            case,scope,nd,nw=line.split('\t')
            rules=(folder/(case+'.rules')).read_text().splitlines()
            docfile=(folder/(case+'.docs')).read_text()
            state=gate(scope,rules); gates[state]+=1
            if state=='barrier' and panel=='natural':
                for t in docfile.splitlines():
                    group['barrier-nominal']+=estimate(t,'FOLD')
                    if case.startswith(('zh-', 'ja-', 'ko-')):
                        group['barrier-nominal-prefix']+=estimate(t,'FOLD')
            if docfile in local:continue
            local.add(docfile)
            lang=case[:2];width=next((n for n in ('short','medium','long') if n in case),'other')
            for mode in ('FOLD','KEYS'):
                r=sum((estimate(t,mode) for t in docfile.splitlines()),Counter())
                summaries[mode]+=r
                if docfile not in seen:group['all-'+mode]+=r
                if mode=='FOLD' and (panel=='natural' or panel=='ud'):
                    group[panel+'-'+lang]+=r
                    if panel=='natural':group[panel+'-'+width]+=r
                    if panel=='natural' and lang in ('zh','ja','ko'):group[panel+'-prefix-'+width]+=r
        print('screen',panel,len(local),'distinct docs sets',dict(gates))
        for mode,r in summaries.items():row(panel+'-'+mode,r)
        seen.update(local)
    for n,r in sorted(group.items()):row(n,r)
