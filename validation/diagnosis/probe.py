from pathlib import Path
from collections import Counter
import re
import sys
sys.path.insert(0,'../../axiom/review')
from short_terms import terms,normal
pairs=((0,1),(1,2),(2,0),(2,3),(3,1),(3,0),(1,0),(2,1),(0,2),(3,2),(1,3),(0,3))
def test(words,docs,positions=(0,1,2,3),bits=223):
  n=max(positions)+1
  tables=[[0]*64 for _ in pairs];loads=[0]*8
  def keys(x,i=0):
    a,b,c,d=positions
    a=x[i+a]&bits;b=x[i+b]&bits;c=x[i+c]&bits;d=x[i+d]&bits
    return ((a-2*b)&63,(b-2*c)&63,(c-2*a)&63,(c-2*d)&63,(d-2*b)&63,(d-2*a)&63,(b-2*a)&63,(c-2*b)&63,(a-2*c)&63,(d-2*c)&63,(b-2*d)&63,(a-2*d)&63)
  for w in words:
    ids=keys(w)
    k=max(range(8),key=lambda bit:(6*sum(bool(x[i]&(1<<bit)) for i,x in zip(ids,tables))-loads[bit],bit))
    loads[k]+=1
    for i,x in zip(ids,tables):x[i]|=1<<k
  def probe(ts,skipinitial):
    starts=matched=examined=left=length=actual=0
    prefixes=set(w[:n]for w in words)
    for d in ts:
      length+=len(d)
      work=0;resume=False
      for i in range(int(skipinitial),len(d)-n+1):
        starts+=1;mask=255
        for slot,row in zip(keys(d,i),tables):
          mask&=row[slot]
          if not mask:break
        if not mask:continue
        matched+=1
        actual+=d[i:i+n] in prefixes
        if resume:continue
        if work>6+i//12:
          left+=len(d)-i;resume=True
        else:work+=1;examined+=1
    return starts,matched,actual,round(100*matched/max(1,starts),2),examined,round(100*left/length,2)
  # Hash aliases at later word positions and across word boundaries.
  corpus=[w+words[(i*37+1)%len(words)][:n-1] for i,w in enumerate(words)]
  probeone=probe(corpus,True)
  selectivity=round(sum(bool(v) for row in tables for v in row)/len(tables)/64,3)
  return selectivity,probeone[3],*probe(docs,False)
def main():
  print('case goal words mode rows alias starts matched exact pct checks replay')
  ext=Path('../../rethink/mine/compounds/external')
  for case in ['ko-medium-tail512','ja-medium-tail128','zh-medium-tail128','ja-medium-head512','ja-medium-tail512','zh-medium-tail512']:
    rules=(ext/(case+'.rules')).read_text().splitlines(); docs=(ext/(case+'.docs')).read_text().splitlines()
    raw=set(w for r in rules[::2]for w in terms(r)); folded=set(normal(w)for r in rules[1::2]for w in terms(r))
    for goal,w,transform in ([('raw',raw,str),('nrm',folded,normal)] if case.startswith('ko') else [('stable',raw|folded,normal)]):
      ws=sorted(s.encode() for s in w); ts=[transform(s).encode() for s in docs]
      for positions,bits,kind in [((0,1,2,3),223,'clear'),((0,1,2,3),255,'exact'),((0,1,2,4),255,'five'),((1,2,4,5),255,'payload')]:
        if any(len(w)<=max(positions)for w in ws):continue
        print(case,goal,len(ws),kind,*test(ws,ts,positions,bits))
if __name__=='__main__':main()
