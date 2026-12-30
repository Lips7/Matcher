"""Count accepted states with one terminal spelling and no further output.
Offline replay of archived mixed fixtures. No engine calls or timing.
"""
from collections import defaultdict, Counter
from itertools import product
from pathlib import Path
import csv
import sys

HERE=Path(__file__).resolve().parent
BASE=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else HERE.parent
sys.path.insert(0,str(BASE/'design'))
from plan import Machine, corpus, fold


def singletons(m):
    depths=[0]*len(m.edges)
    for i,edges in enumerate(m.edges):
        for j in edges.values():
            assert j>i
            depths[j]=depths[i]+1
    # Store the width of the sole direct terminal, zero means generic chain.
    widths={}
    for node in m.headidx:
        expected=m.ends[node]
        h=expected[0]
        n=len(m.keys[h])
        tag=n if n==depths[node] and m.table[h][-1]<0 else 0
        assert bool(tag)==(len(expected)==1 and n==depths[node])
        got=[]
        while h>=0:
            got.append((h,tag or len(m.keys[h])))
            if tag:break
            h=m.table[h][-1]
        assert got==[(i,len(m.keys[i])) for i in expected]
        widths[node]=tag
    return depths,widths


def scan(m,depths,widths,data):
    node=0
    for end,b in enumerate(data,1):
        while node and b not in m.edges[node]:
            node=m.fail[node]
        node=m.edges[node].get(b,0)
        if node in widths:
            yield node,end,m.ends[node]


def check():
    # Earliest start with tie by earliest end, compare the conservative
    # continuation after the first hit with every lexical occurrence.
    n_checks=0
    for words in [('a','a','aa','aba','ba'),('bc','bc','c','abcd','bcx'),
                  ('b','ab','bb','abc','aab','a'),('a','ba','aab','bca')]:
        g=defaultdict(dict)
        for i,w in enumerate(words):
            g[w][str(i)]=[(i,False,1,0)]
        m=Machine(g)
        depths,widths=singletons(m)
        mini=min(map(len,m.keys))
        for k in range(7):
            for chars in product(b'abc',repeat=k):
                data=bytes(chars)
                expected=min(((j-len(w),j,i) for j in range(1,k+1)
                              for i,w in enumerate(m.keys) if data[:j].endswith(w)),default=None)
                got=None
                node=0
                for end,b in enumerate(data,1):
                    if got is not None:
                        age=end-1-got[0]
                        threshold=mini+2*((age-mini)//2)
                        if threshold>=m.maxlen or depths[node]<=threshold:break
                    while node and b not in m.edges[node]:node=m.fail[node]
                    node=m.edges[node].get(b,0)
                    if node in widths:
                        i=m.ends[node][0]
                        item=(end-len(m.keys[i]),end,i)
                        if got is None and widths[node]:
                            got=item
                            break
                        got=min(got,item) if got is not None else item
                assert expected==got
                n_checks+=1
    print('earliest oracle',n_checks)


def run():
    with (BASE/'independent/reach.tsv').open() as f:
        path={r['name']:r for r in csv.DictReader(f,delimiter='\t')}
    sums=defaultdict(Counter)
    columns='sets docs states direct_states accepts reports direct inherited_single multiple new_multi_fallback'.split()
    with (HERE/'compact.tsv').open('w') as output:
        out=csv.writer(output,delimiter='\t',lineterminator='\n')
        out.writerow(['name','family','width','remap','no_scalar','over128','over512']+columns)
        for src,name,width,band,docs,groups,facts,folded in corpus():
            r=path[name]
            family=r['family']
            if not int(r['tables']): continue
            m=Machine(groups)
            depths,widths=singletons(m)
            c=Counter(sets=1,docs=len(docs),states=len(widths),direct_states=sum(v!=0 for v in widths.values()))
            no_scalar=folded or m.keys[len(m.keys)//2][0]<128
            lens=[len(t.encode()) for t in docs]
            large=sum(n>128 for n in lens)
            largest=sum(n>512 for n in lens)
            # Restrict operation totals to full-document exposures. For other
            # groups only the remap and size data are needed by prepare.py.
            if r['docs']==r['through']:
                for t in docs:
                    for node,end,x in scan(m,depths,widths,t.translate(fold).encode()):
                        c['accepts']+=1
                        c['reports']+=len(x)
                        if widths[node]:
                            c['direct']+=1
                        elif len(x)==1:
                            c['inherited_single']+=1
                        else:
                            c['multiple']+=1
                            c['new_multi_fallback']+=len(m.keys[x[0]])==depths[node]
                assert c['accepts']==int(r['heads_seen'])
                assert c['reports']==int(r['reports'])
                sums[family,width].update(c)
            out.writerow([name,family,width,int(m.remap),int(no_scalar),large,largest]+[c[k] for k in columns])
    print('family width',*columns,'saved%of_accepts saved%of_reports')
    for (family,w),c in sorted(sums.items()):
        print(family,w,*(c[k] for k in columns),*(f"{c['direct']/max(1,c[k]):.2%}" for k in ('accepts','reports')))


if __name__=='__main__':
    check()
    run()
