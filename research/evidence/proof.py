"""Reconstruct the live prefix directly from strings, not the DFA builder."""
from itertools import product
from collections import Counter
from pathlib import Path
import sys
m=dict(s.split('\t',1) for s in Path(sys.argv[1]).read_text().split('\n') if s)
assert all(len(k)==1 and v and not any('A'<=x<='Z' for x in v) for k,v in m.items())
assert all(m.get(chr(c),chr(c))==chr(c).lower() for c in range(128))
def fold(word):
    return ''.join(m.get(c,c) for c in word).encode()
def dictionary(words,kind):
    terms=[(len(words)-i,kind=='mixed' and i%2==0,w.encode(),fold(w)) for i,w in enumerate(words)]
    keys={k for _,_,_,k in terms}
    low=min(map(len,keys)); high=max(map(len,keys))
    prefixes={k[:n] for k in keys for n in range(1,len(k)+1)}
    return terms,low,high,prefixes
def match(text,dictionary,tot):
    terms,low,high,prefixes=dictionary
    source=text.encode()
    view=fold(text)
    starts=[]; ends=[]; parts=[]; source_end=0
    for c in text:
        piece=fold(c)
        starts.extend([source_end]*len(piece))
        source_end+=len(c.encode())
        ends.extend([source_end]*len(piece))
        parts.append((c,piece,source_end))
    oracle=[]
    for id,raw,word,key in terms:
        if raw:
            at=source.find(word)
            if at>=0: oracle.append((at,at+len(word),id))
        else:
            at=view.find(key)
            if at>=0: oracle.append((starts[at],ends[at+len(key)-1],id))
    expected=min(oracle,default=None)
    emitted=copied=distance=0
    best=None; rejected=set()
    for c,piece,end in parts:
        copied=0 if not c.isascii() and c in m else copied+len(piece)
        for skip in range(len(piece)-1,-1,-1):
            emitted+=1
            for id,raw,word,key in terms:
                if not view.endswith(key,0,emitted):continue
                lo=emitted-len(key)
                if len(key)<=copied:
                    start=end-len(key)
                else:
                    start=starts[lo]
                assert (start,end)==(starts[lo],ends[emitted-1])
                if raw and source[start:end]!=word:
                    rejected.add(id);tot['reject']+=1
                    continue
                if id in rejected: tot['reject_then_valid']+=1
                cand=start,end,id
                if best:
                    if cand[:2]==best[:2]:tot['ties']+=1
                    if cand[0]<best[0]:tot['earlier_after_later']+=1
                    best=min(best,cand)
                else:best=cand
                distance=max(distance,len(key)+skip)
        if distance:
            # The rounded DFA interval contains only rows deeper than
            # the previous even displacement relative to the shortest key.
            depth=max(n for n in range(min(emitted,high)+1) if not n or view[emitted-n:emitted] in prefixes)
            threshold=low+2*((distance-low)//2)
            assert emitted-distance>=0 and starts[emitted-distance]>=best[0]
            if depth<=threshold:
                tot['settled_before_end']+=int(emitted<len(view))
                break
            distance+=1
    assert best==expected,(text,terms,best,expected)
    tot['inputs']+=1
    tot['comparisons']+=len(terms)
    tot['bytes']+=len(source)
    tot['steps']+=emitted
    tot['winner']+=best is not None
pools=[
    ('abAB-', ['ABC','b','Ab','abc','A','abbA','aB','B','AAAB','abAA','aaA','bb']),
    ('aAＡßsS-', ['ß','s','aSS','aß','A','SS','Ｓa','ssA','sS','ASSs','Ａ','ßß']),
    ('fFiIﬃﬁ-',['f','i','FI','f','ﬃ','if','ﬁ','ffi','F','fi','FFi','fffi']),
    ('αΑßSsKK-',['αΑ','α','Α','ασ','K','kα','ß','ss','K','K','Kß','αss']),
    ('😀™tTmM-', ['tm','t','😀T','m','T','™','™','😀tm','TM','mt','😀','™mt']),
]
for kind in ('mixed','normalize'):
    totals=Counter()
    for chars,words in pools:
        d=dictionary(words,kind)
        for n in range(5):
            for x in product(chars,repeat=n):match(''.join(x),d,totals)
    print(kind,dict(totals))
