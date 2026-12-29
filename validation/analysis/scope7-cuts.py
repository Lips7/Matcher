"""Off-clock model for prefix/suffix ownership. No Matcher build required.
Compare the exact source spans and both boundary classes, before rule aggregation.
"""
from pathlib import Path
from argparse import ArgumentParser
from itertools import product,chain
from collections import Counter
p=ArgumentParser(description=__doc__)
p.add_argument('--repo',type=Path,default=Path('/workspace/Matcher'))
a=p.parse_args()
m=dict(s.split('\t',1) for s in (a.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if s)
assert all(m.values())
def transform(c):return m.get(c,c)
words=['ж','жж','жжж','社','会','株式会社','ж株','ж社','α','αα','α社','社α','к','кж','кжж','кжжж','жк','ё']
assert all(transform(c)==c for w in words for c in w)
alphabet=set(''.join(words))
width=max(len(w.encode()) for w in words)
def events(s,mode):
    pos=[0]
    for c in s:pos.append(pos[-1]+len(c.encode()))
    full=mode=='complete'
    split=0 if full else next((i for i,c in enumerate(s) if c in m and (ord(c)>65535 or not alphabet.isdisjoint(m[c]))),len(s))
    out=Counter()
    def search(base,last,projected):
        seq=s[base:last]
        if projected:
            owners=[i for i in range(base,last) for _ in transform(s[i])]
            seq=''.join(map(transform,seq))
        else:owners=range(base,last)
        for w in words:
            j=seq.find(w)
            while j>=0:
                t=j+len(w)
                a,b=owners[j],owners[t-1]+1
                j0,j=j,seq.find(w,j+1)
                if projected and b<=split:continue
                assert s[a:b]==w or projected
                if s[a:b]==w:
                    out[('raw',w,pos[a],pos[b],s[a-1:a],s[b:b+1])]+=1
                if projected:
                    left=seq[j0-1:j0]
                    right=seq[t:t+1]
                else:
                    left=transform(s[a-1])[-1] if a else ''
                    right=transform(s[b])[0] if b<len(s) else ''
                out[('folded',w,pos[a],pos[b],left,right)]+=1
    if not full:
        start=next((i for i,c in enumerate(s[:split]) if not c.isascii()),split) if mode=='skip' else 0
        search(start,split,False)
    if split<len(s):
        at=max(0,pos[split]-width-4)
        base=next(i for i in range(split,-1,-1) if pos[i]<=at)
        search(base,len(s),True)
    return out,split
stats=Counter()
symbols=' жЖяα𝛂⼀㍿社ßĿ🙂кё'
samples=chain((''.join(z) for z in product(symbols,repeat=3)),(head+suffix for head in ['ж'*32,'🙂'*8+'кжж','ß'*7+'ж'*4,' '*128+'α','⼀жĿ'*8+'кжжж','ы'*64+'жжж','к'*61+'жжж','x'*258+'ж'] for suffix in ('Ж','𝛂','㍿','ЖжЖ','㍿社㍿','Яжё','👋ж㍿','кжжж⼀','кЖжЖ','жЖЯ','жßЖ')),(('x'*20+'кжжж'+c+'жжжα') for c in m))
for text in samples:
    reference,_=events(text,'complete')
    ordinary,cut=events(text,'direct')
    skipped,_=events(text,'skip')
    assert reference==ordinary==skipped,(text,reference-ordinary,ordinary-reference,skipped-reference)
    stats.update(dict(texts=1,projected=int(cut<len(text)),nonempty_prefix_cut=int(0<cut<len(text)),events=sum(reference.values())))
print('Keys',len(m),'literals',len(words),'max literal bytes',width)
print(dict(stats))
print('Boundaries compared as neighbor scalars. Both the direct and optional ASCII-prefix-skip models agree.')
