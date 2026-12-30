"""Replay the exact first-change pass on inputs with folded complete queries."""
from pathlib import Path
from collections import Counter,defaultdict
import csv,sys,functools
src=Path(sys.argv[1]);maps=Path(sys.argv[2])
mask=(maps/'transform_scalar_mask.bin').read_bytes()
table=(maps/'transform_prefix.bin').read_bytes()[14*256:15*256]
def changes(c):return bool(mask[2*ord(c)+1]&64)
index={r[2]:Path(r[1])/(r[2]+'.docs') for r in csv.reader((src/'inputs.tsv').open(),delimiter='\t')}
@functools.cache
def documents(name):
 return index[name].read_bytes().rstrip(b'\n').split(b'\n')
@functools.cache
def estimate(data):
    n=len(data)
    starts={};off=0
    for c in data.decode('utf8'):
        starts[off]=changes(c);off+=len(c.encode())
    assert off==n
    first=next((i for i in starts if starts[i]),n)
    candidates=[i for i in starts if i<n-1 and table[data[i]] & (1<<((data[i+1]&63)>>3))]
    assert first==n or first in candidates
    def run(w,opt):
        stats=Counter()
        def done(stop):
            assert stop==first,(w,opt,stop,first)
            return stats
        i=0
        if n>= (65 if opt=='trial' else w+1 if opt in ('early','both') else 128):
            while i+w<n or (opt in ('last','both','trial') and i<n-1):
                stats['blocks']+=1
                end=min(i+w,n-1)
                pending=[j for j in candidates if i<=j<end]
                if len(pending)>w//8:break
                for j in pending:
                    stats['checks']+=1
                    if starts[j]:return done(j)
                i=end
                if opt=='trial' and end==n-1:return done(n)
        while i<n and i not in starts:i+=1
        while i+8<=n:
            stats['words']+=1
            leads=[j for j in range(i,i+8) if data[j]>=192]
            if len(leads)>1:break
            if leads:
                stats['checks']+=1
                if starts[leads[0]]:return done(leads[0])
            i+=8
        for j in range(i,n):
            if j not in starts:continue
            stats['tail']+=1
            if starts[j]:return done(j)
        return done(n)
    return {(w,variant):run(w,variant) for w in (64,32,16) for variant in ('base','last','early','both','trial')}
summary=defaultdict(Counter)
for r in csv.DictReader((src/'calls.tsv').open(),delimiter='\t'):
 if r['api']!='find_all_into' or r['table']!='1':continue
 name=r['name'];text=documents(name)[int(r['row'])]
 assert len(text)==int(r['bytes'])
 span=name.split('-')[1]
 if span not in ['short','medium','long']:span='software'
 for (w,v),values in estimate(text).items():
    c=summary[span,w,v];c['docs']+=1;c.update(values)
print('group width test docs vector_blocks word_blocks exact_checks tail_chars')
for (g,w,v),c in sorted(summary.items()):print(g,w,v,*(c[x] for x in ['docs','blocks','words','checks','tail']))
