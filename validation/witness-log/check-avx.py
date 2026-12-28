from random import Random
import math
def rows(entries, n):
    m=[[0]*n for _ in range(6)]
    free=0
    for a,b,c,d in entries:
        hs=[(x+y)%n for x,y in [(a,b),(b,c),(c,a),(c,d),(d,b),(d,a)]]
        if free==0:free=255
        once=twice=0
        for t,i in zip(m,hs):
            twice |= once&t[i]
            once |= t[i]
        b=(twice&free) or (once&free) or free
        b=b&(-b)
        free^=b
        for t,i in zip(m,hs):
            t[i]|=b
    return sum(math.prod(sum(bool(t&(1<<b)) for t in row) for row in m) for b in range(8))/(n**6)
for words in [[(x,)*4 for x in range(96)],[(x,17*x+1,5*x+x//7,x//2+1) for x in range(96)], [int((i*0x9e3779b9)%2**32).to_bytes(4,'little') for i in range(96)]]:
    for n in [32,48,64,96]:
        print(n,[(k,round(rows(words[:n],k)*48,3)) for k in [16,32]])
