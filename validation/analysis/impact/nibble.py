from masks import *
for nm,r in A.items():
 if not r['index'].startswith('prefix'):continue
 lang=nm[:2]
 lines=(D/(nm+'.rules')).read_text().splitlines()
 alpha=set(''.join(w for w,_,_ in terms(lines,True)))
 V={c for c,v in N.items() if not alpha.isdisjoint(v)}
 H=trigrams(V)
 print(nm,end=' ')
 for w in (64,16):
  masked={(p[0]%w,p[1]%w,q%w) for p,v in H.items() for q in v}
  C=Counter()
  for width in ['medium','long']:
   case=nm.replace('-medium-','-'+width+'-')
   for doc in (D/(case+'.docs')).read_text().splitlines():
    n=sum(len(h)>=3 and (h[0]%w,h[1]%w,h[2]%w) in masked for c in doc for h in [c.encode()])
    C[width]+=n;C[width+'docs']+=int(n>0)
  print(w,*(C[k] for k in ['medium','mediumdocs','long','longdocs']),end=' | ')
 print()
