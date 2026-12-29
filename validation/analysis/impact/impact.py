"""Compile a conservative dictionary-specific source-key set for natural mixed dictionaries."""
from collections import defaultdict,Counter
from pathlib import Path
import csv,re
S=Path('/workspace/scratch')
D=S/'rethink/mine/compounds/external'
F=S/'ongoing/diagnosis/notes/final-activation.txt'
A={r['case']:r for r in csv.DictReader(F.open(),delimiter=' ')}
E=next((S/'review-target/debug/build/matcher_rs').glob('*/out/word_edges.bin')).read_bytes()
N=dict(row.split('\t') for row in Path('../transform-review/source/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
T=str.maketrans(N)
assert all(len(c)==1 and v and c!=v for c,v in N.items())
assert all(bool(E[ord(c)]&2)==bool(E[ord(v[-1])]&1) and bool(E[ord(c)]&4)==bool(E[ord(v[0])]&1) for c,v in N.items())
B={c for c,v in N.items() if not v.isascii()}
L={c for c in N if bool(E[ord(c)]&1)!=bool(E[ord(c)]&2)}
R={c for c in N if bool(E[ord(c)]&1)!=bool(E[ord(c)]&4)}
def terms(lines, normalize):
 return {(t.replace(r'\b','').translate(T) if normalize else t.replace(r'\b',''), t.startswith(r'\b'),t.endswith(r'\b')) for row in lines for x in re.split('[~&|]',row) for t in [re.sub(r'\{[0-9,]+\}$','',x)]}
def classify(lines):
 raw=terms(lines[::2],False)
 mapped=terms(lines[1::2],True)
 words={k for k,l,r in mapped}
 letters=set(''.join(words))
 assert all(words)
 # One-character images are relevant exactly if the image occurs in an indexed transformed word.
 # For multi-character images cover both strict containments and the two proper overlaps.
 m=max(map(len,N.values()))
 subs={w[i:j] for w in words for i in range(len(w)) for j in range(i+1,min(len(w),i+m)+1)}
 starts={w[:i] for w in words for i in range(1,min(len(w),m)+1)}
 ends={w[-i:] for w in words for i in range(1,min(len(w),m)+1)}
 creates={c for c,v in N.items() if v in subs}
 for c,v in N.items():
  if len(v)<=1 or c in creates or letters.isdisjoint(v):continue
  if any(v[:i] in ends or v[-i:] in starts for i in range(1,len(v))) or any(v[i:j] in words for i in range(len(v)) for j in range(i+1,len(v)+1)):
   creates.add(c)
 destroys=letters.intersection(N)
 guards=set()
 if any(left and E[ord(w[0])]&1 for w,left,right in mapped):guards.update(L)
 if any(right and E[ord(w[-1])]&1 for w,left,right in mapped):guards.update(R)
 raw_unstable={c for w,l,r in raw for c in w if c in N}
 return dict(raw=len(raw),transformed=len(mapped),letters=len(letters),creates=creates,destroys=destroys,guards=guards,impact=creates|destroys|guards,raw_unstable=raw_unstable)
if __name__=='__main__':
 print('maps',len(N),'outputs',len(B),'left',len(L),'right',len(R),'both',len(L|R),'max',max(map(len,N.values())))
 print('language-band-size route raw transformed letters create destroy guards impact raw_unstable leads two_byte e3 coarse_pairs')
 for name,r in A.items():
  data=classify((D/(name+'.rules')).read_text().splitlines())
  I=data['impact']
  H={c.encode() for c in I}
  print(name,r['index'],*(len(v) if isinstance(v,set) else v for v in data.values()),','.join('%02x'%j for j in sorted({b[0] for b in H})),len({b[:2] for b in H}),','.join('%02x'%j for j in sorted({b[1] for b in H if b[0]==227})),len({(b[0],b[1]>>3 if len(b)>1 else 0) for b in H}))

