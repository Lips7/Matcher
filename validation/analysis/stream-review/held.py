"""Resolve software panel Quads-to-DFA suffixes for complete walks, given VBMI."""
from routes import *
from itertools import combinations
# Reuse the 12 filters and lane assignment from the existing offline calculator.
p=root.parents[1]/'tenth'/'general-count.py'
s=p.read_text()
exec(s[s.index('clear='):s.index('def model(')])
path=scratch/roots['held']/'external'
print('name row bytes resume tail lexical probe dense_decision')
for line in (path/'index.tsv').read_text().splitlines():
    name,kind,nd,nw=line.split('\t')
    if not name.endswith(('mix128','control64')):continue
    words=sorted({w.replace(r'\b','').encode() for r in (path/(name+'.rules')).read_text().splitlines() for w in re.split('[&~]',r)})
    assert len(words)==int(nw)
    if name.endswith('control64'):
        # No three bytes can touch all words, so rare_bytes must fail.
        choices=sorted(set(b''.join(words)))
        assert not any(all(not set(c).isdisjoint(w) for w in words) for c in combinations(choices,3)),name
        continue
    filters,_=build(words,64,-2)
    for i,text in enumerate((path/(name+'.docs')).read_text().split('\n')[:int(nd)]):
        data=text.translate(table).encode()
        clear_data=data.translate(clear)
        work=0
        for at in range(len(data)-3):
            flag=255
            for t,j in zip(filters,pairs(*clear_data[at:at+4],-2,63)):
                flag&=t[j]
                if not flag:break
            if not flag:continue
            if work>6+at//12:
                while data[at]&0xc0==0x80:at+=1
                body=data[at:]
                ends=set()
                for word in words:
                    j=body.find(word)
                    while j>=0:
                        ends.add(j+len(word))
                        j=body.find(word,j+1)
                probe=sum(k<=384 for k in ends)
                print(name,i,len(data),at,len(body),len(ends),probe,probe>=24)
                break
            work+=1
