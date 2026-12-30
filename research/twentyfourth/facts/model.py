"""Full-document model of nominating proof decisions. No call to the measured program."""
import csv, sys
from collections import defaultdict,Counter
from pathlib import Path
BASE=Path(__file__).resolve().parent
O=BASE.parents[1]
sys.path.insert(0,str(O/'fourteenth/pipeline'))
from census import fold,norm,parse,approve,positions
families={'case':'continuum/unstable/novel','langs':'continuum/unstable/language',
       'natural':'rethink/mine/compounds','rules':'horizon/scope-log/ordinary',
       'west':'flow/data','confirm':'flow/confirm-log/work/data','hold':'horizon/hold/data',
       'software':'ongoing/tenth/held/data','books':'ongoing/eleventh/books/fixed/data',
       'vocab':'ongoing/twelfth/vocabulary/prepared/data'}
def evaluate(lines,docs):
    groups,facts,rules=parse(lines)
    fan=Counter()
    for p,v in rules:
        for f in p+v:
            for term,g in facts[f][2]: fan[term]+=1
    seed=[min(p,key=lambda f:(max(fan[k] for k,g in facts[f][2]),facts[f][2])) for p,v in rules]
    prog=defaultdict(list)
    for i,(p,v) in enumerate(rules):
        assert len(set(p+v))==len(p+v)
        rest=[f for f in p if f!=seed[i]]
        arg=(rest+v)[0] if rest+v else None
        kind='direct' if not rest+v else 'wide' if len(rest+v)>1 else 'positive' if rest else 'negative'
        prog[seed[i]].append((i,kind,arg))
    n_links=max([0]+[i+1 for group in prog.values() for i,_,_ in group[:-1]])
    acc=Counter(sets=1,rules=len(rules),facts=len(facts),slots=len(facts)+n_links,shared=sum(len(g)>1 for g in prog.values()))
    # Only the staged grammar is modelled. In each view a thresholded
    # fact here has one spelling, so raw & normalized arrival order is unambiguous.
    for text in docs:
        normal=text.translate(fold)
        src=[];stop=[]
        offset=0
        for ch in text:
            n=len(norm.get(ch,ch))
            src.extend([offset]*n)
            offset+=len(ch.encode())
            stop.extend([offset]*n)
        data=text.encode()
        actual=defaultdict(list)
        for key,aliases in groups.items():
            for x in positions(normal,key):
                y=x+len(key)
                a,b=src[x],stop[y-1]
                for term,row in aliases.items():
                    for f,raw,n,g in row:
                        if raw:
                            if data[a:b]!=term.encode(): continue
                            if g:
                                i=len(data[:a].decode()); j=i+len(term)
                                if not approve(text,i,j,g): continue
                        elif g and not approve(normal,x,y,g): continue
                        actual[f].append((a,b))
        ready={}
        for f,spans in actual.items():
            n=facts[f][1]
            if len(spans)>=n:
                end=sorted(b for a,b in spans)[n-1]
                a,b=min(spans)
                ready[f]=((a,max(b,end)),end)
        want={}
        for i,(p,v) in enumerate(rules):
            if all(f in ready for f in p) and not any(f in ready for f in v):
                a,b=min(ready[f][0] for f in p)
                want[i]=(a,max(b,max(ready[f][1] for f in p)))
        got={}
        old=0; new=0; nominations=0
        for f,(initial,end) in ready.items():
            old+=1;new+=1
            if not prog.get(f):continue
            acc['seeds']+=1
            if len(prog[f])>1: acc['fan']+=len(prog[f])
            for i,kind,arg in prog[f]:
                acc[kind]+=1
                old+=1+int(i<n_links)
                new+=int(i<n_links)
                nominations+=1
                old+= (1+int(i+1<len(rules))) if kind!='direct' else 0
                anchor=initial; last=end
                if kind=='positive':
                    if arg not in ready: continue
                    anchor=min(anchor,ready[arg][0]);last=max(last,ready[arg][1])
                elif kind=='negative':
                    if arg in ready: continue
                elif kind=='wide':
                    new+=2+int(i+1<len(rules))
                    if i not in want: continue
                    got[i]=want[i];continue
                got[i]=(anchor[0],max(anchor[1],last))
        assert got==want
        acc.update(docs=1,partial=len(actual)-len(ready),ready=len(ready),candidates=nominations,
                   wins=len(got),rejected=nominations-len(got),miss=not got,
                   touched_miss=not got and bool(ready),candidate_miss=not got and bool(nominations),
                   old_steps=old,new_steps=new)
    return acc

def run():
    by=defaultdict(Counter)
    with open('model.tsv','w') as out:
        cols='sets rules facts slots shared docs partial ready seeds candidates direct positive negative wide fan wins rejected miss touched_miss candidate_miss old_steps new_steps'.split()
        print('family','name','width',*cols,file=out,sep='\t')
        for family,sub in families.items():
            root=O.parent/sub/'external'
            for row in (root/'index.tsv').read_text().splitlines():
                name,kind,nd,nw=row.split('\t')
                if kind!='mixed': continue
                width='all' if family=='software' else name.split('-')[-2 if family in ('books','vocab') else 1]
                lines=(root/(name+'.rules')).read_text().splitlines()
                docs=(root/(name+'.docs')).read_text().splitlines()
                assert len(lines)==int(nw) and len(docs)==int(nd)
                c=evaluate(lines,docs)
                by[family,width]+=c
                if family not in ('software','vocab','books'):by['ordinary',width]+=c
                print(family,name,width,*(c[k] for k in cols),file=out,sep='\t')
    print('family width',*cols)
    for (family,width),c in sorted(by.items()):print(family,width,*(c[k] for k in cols))
if __name__=='__main__':run()
