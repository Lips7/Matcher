from impact import *
from collections import Counter
P=Counter(c.encode()[:2] for c in B if len(c.encode())>=3)
def assign(b,threshold,mode):
 if len(b)==2:return 0
 if mode==0:
  if P[b[:2]]<=threshold:return 1+b[1]%3
  return 4+(b[0]&3)
 if mode==1:
  if P[b[:2]]<=threshold:return 1+b[1]%3
  return 4+((b[0]>>1)&3)
 if mode==2:
  if P[b[:2]]<=threshold:return 1+b[1]%3
  return 4+((b[0]*7>>2)&3)
 if mode==3:
  if P[b[:2]]<=threshold:return 1+b[1]%3
  return 4+((b[0]^(b[0]>>2))&3)
 if mode==4:
  if P[b[:2]]<=threshold:return 1+b[1]%3
  return 4+(((b[0]>>2)^(b[0]>>1))&3)
 if mode==5:
  if P[b[:2]]<=threshold:return 1+b[1]%3
  return 4+((b[0]*5>>3)&3)
 if mode==6:
  if P[b[:2]]<=threshold:return 1+b[1]%3
  return 4+((b[0]*5>>2)&3)
 if mode==7:
  if P[b[:2]]<=threshold:return 1+b[1]%3
  return 4+((b[0]*3>>2)&3)
def table(threshold,mode,w):
 T=[[0]*w for j in range(3)]
 for c in B:
  b=c.encode()
  x=1<<assign(b,threshold,mode)
  for i,j in enumerate(b[:3]): T[i][j%w]|=x
  if len(b)==2:T[2]=[k|x for k in T[2]]
 return T
def test(b,T,w):
 x=T[0][b[0]%w]&T[1][b[1]%w]
 if w==16 and len(b)==2:return True
 return x and (len(b)==2 or (x&T[2][b[2]%w]))
if __name__=='__main__':
 counts={lang:Counter(c.encode() for width in ('medium','long') for c in (D/f'{lang}-{width}-head128.docs').read_text() if not c.isascii()) for lang in ('ja','zh','ko','hi','ar','he')}
 for threshold in [4,8]:
  for mode in range(8):
   print(threshold,mode,' '.join(str(assign(bytes([a,139,135]),threshold,mode)) for a in [224,225,226,227,234,239,240]),end=' -> ')
   for w in (64,16):
    T=table(threshold,mode,w)
    assert all(test(c.encode(),T,w) for c in B)
    print(*(sum(n for k,n in counts[l].items() if test(k,T,w)) for l in counts),end=' / ')
   print()
