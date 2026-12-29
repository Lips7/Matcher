"""Independent tiny scalar-level counterexample search for full-query source evidence."""
from itertools import product
from collections import Counter
from contact import Contact

lower=str.maketrans('ABCDEFGHIJKLMNOPQRSTUVWXYZ','abcdefghijklmnopqrstuvwxyz')
norm={chr(i):chr(i+32) for i in range(65,91)}
norm.update({'ß':'ss','™':'tm','⑴':'(1)','Ａ':'a'})
fold=str.maketrans(norm)

def locations(view,key):
    i=view.find(key)
    while i>=0:
        yield i,i+len(key)
        i=view.find(key,i+1)

def classes(s,i,j,edge_map):
    left=edge_map.get(s[i-1],s[i-1])[-1] if i else ' '
    right=edge_map.get(s[j],s[j])[0] if j<len(s) else ' '
    return (not left.isalnum(),not right.isalnum())

# Every item is a list of original raw aliases and a list of normalized keys.
plans=[(('A','a','Aa'),('a','aa','aaa')),
       (('SS','ß','sS','ßs'),('ss','sss','sa')),
       (('s','x'),('s','as','sa','ssa')),
       (('Tm','Ａ'),('tm','a','tma')),
       (('dog','Dog','DOG'),('dog',)),
       (('⑴','A'),('1','a','(1)a')),
       (('Aa','ß'),('ssa','satm','tmss','ssss'))]
documents=['DOG™','™DOG','⑴DOG⑴','ßß','a™ß','xＡＡa','ßa™','Ａß™⑴']
for n in range(1,5):
    documents.extend(''.join(s) for s in product('asASß™⑴ x',repeat=n))
counts=Counter()
for raw,keys in plans:
    c=Contact([w.translate(fold) for w in raw]+list(keys),fold)
    for source in documents:
        ascii_only=source.translate(lower)
        actual=source.translate(fold)
        if actual==ascii_only:continue
        counts['edited']+=1
        r0,r1,r2,exact=c.add(source)
        if r2:
            counts['fallthrough']+=1
            continue
        assert not exact
        counts['clear']+=1
        # Enumerate each occurrence with its exact source range and both boundary
        # bits. Equality covers guard unions, vetoes and overlapping thresholds.
        positions=[i for i,ch in enumerate(source) for _ in ch.translate(fold)]
        for w in raw:
            wanted=list(locations(source,w))
            predicted=[(i,j) for i,j in locations(ascii_only,w.translate(fold)) if source[i:j]==w]
            assert predicted==wanted
            counts['raw_occurrences']+=len(wanted)
        for w in keys:
            wanted=[(positions[i],positions[j-1]+1,classes(actual,i,j,{}))
                    for i,j in locations(actual,w)]
            predicted=[(i,j,classes(source,i,j,norm)) for i,j in locations(ascii_only,w)]
            assert predicted==wanted
            counts['wrong_guard_if_raw']+=sum(c!=classes(source,i,j,{}) for i,j,c in predicted)
            counts['normalized_occurrences']+=len(predicted)
assert counts['wrong_guard_if_raw']>0
assert classes('DOG™',0,3,{})==(True,True) and classes('DOG™',0,3,norm)==(True,False)
assert Contact(['dog'],fold,ascii_folded=False).add('DOG')==(True,True,True,True)
print('dictionaries',len(plans))
for name in sorted(counts): print(name,counts[name])
