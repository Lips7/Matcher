"""Bound the state cost of semantic components on normalized + raw archived mixed panels."""
from collections import Counter,defaultdict
import csv,sys,hashlib
from pathlib import Path
from math import prod
BASE=Path(__file__).resolve().parent
O=BASE.parents[1]
sys.path.insert(0,str(O/'twentyfourth/facts'))
from model import families,parse,fold,norm,positions,approve

def rows(path):
    with open(path) as f:yield from csv.DictReader(f,delimiter='\t')

def corpus():
    reference_path=O/'twentyfourth/facts/model.tsv'
    expected={r['name']:r for r in rows(reference_path)}
    for family,sub in families.items():
        root=O.parent/sub/'external'
        for row in (root/'index.tsv').read_text().splitlines():
            name,kind,nd,nw=row.split('\t')
            if kind!='mixed':continue
            ref=expected[name]
            assert family==ref['family']
            width=ref['width']
            lines=(root/(name+'.rules')).read_text().splitlines()
            docs=(root/(name+'.docs')).read_text().splitlines()
            assert len(lines)==int(nw) and len(docs)==int(nd)
            groups,facts,rules=parse(lines)
            assert len(facts)==int(ref['facts']) and len(rules)==int(ref['rules'])
            yield name,family,width,docs,groups,facts,rules,ref

def ordinary(family):return family not in ('books','vocab','software')
def components(facts,rules):
    parent=list(range(len(facts)))
    def root(k):
        while parent[k]!=k:
            parent[k]=parent[parent[k]]
            k=parent[k]
        return k
    for i,(p,v) in enumerate(rules):
        for k in p+v:
            parent[root(k)]=root(p[0])
    bins=defaultdict(lambda:([],[]))
    for f in range(len(facts)):bins[root(f)][0].append(f)
    for rid,(p,v) in enumerate(rules):bins[root(p[0])][1].append(rid)
    return list(bins.values())

if __name__=='__main__':
    totals=defaultdict(Counter)
    for name,family,w,docs,groups,facts,rules,ref in corpus():
        if w not in ('short','all'):continue
        cc=components(facts,rules)
        ct=Counter(n=1,rules=len(rules),facts=len(facts),cc=len(cc))
        for size in (2,4,8):
            small=[(fs,rs) for fs,rs in cc if len(fs)<=size]
            ct['all'+str(size)]=len(small)==len(cc)
            ct['facts'+str(size)]=sum(len(fs) for fs,_ in small)
            ct['states'+str(size)]=sum(1<<len(fs) for fs,_ in small)
        for fs,rs in cc:
            if len(rs)==1:ct['private']+=len(fs)
            if all(not rules[r][1] for r in rs):ct['noveto']+=len(fs)
            if all(rules[r][1] for r in rs):ct['veto']+=len(fs)
        if ordinary(family):totals['ordinary']+=ct
        totals[family]+=ct
    fields='n rules facts cc private noveto veto all2 facts2 states2 all4 facts4 states4 all8 facts8 states8'.split()
    print('group',*fields)
    for g,c in totals.items():print(g,*(c[f] for f in fields))
