import runpy
s=runpy.run_path('prefix-fold.py')
def optimize(keys,groups):
 rows={}
 for k in keys:
  if len(k)==3:
   a,b,c=k
   rows.setdefault((a,b),set()).add(c)
 products=list({tuple(sorted((x,y) for x,y in rows if x==a)) for a,b in rows})
 products.sort()
 def dims(xs):return ({a for a,_ in xs},{b for _,b in xs},set.union(*(rows[k]for k in xs)))
 def cost(xs):
  a,b,c=dims(xs)
  return len(a)*len(b)*len(c)
 while len(products)<groups:
  best=(0,None)
  for k,xs in enumerate(products):
   base=cost(xs)
   for axis in [lambda e:len(rows[e]),lambda e:e[1],lambda e:min(rows[e]),lambda e:max(rows[e])]:
    v=sorted(xs,key=axis)
    for j in range(1,len(v)):
     d=base-cost(v[:j])-cost(v[j:])
     if d>best[0]:best=(d,(k,v[:j],v[j:]))
  if not best[0]:break
  k,x,y=best[1]
  products[k]=x;products.append(y)
 print('volume',sum(map(cost,products)))
 print(' '.join(f'{hex(min(a))}/{len(b)}x{len(c)}' for a,b,c in map(dims,products)))
 for a,b,c in map(dims,products):
  if 0xe3 in a:print('E3',sorted(i-128 for i in b),len(c))
 return list(map(dims,products))
for m in ['FOLD','KEYS']:
 for n in [7,8,12,15]:optimize(s[m],n)
