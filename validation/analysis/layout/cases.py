"""Offline confirmation of ordinary dense character exposure in the fixed layout panel."""
import csv
from pathlib import Path
import os
ROOT=Path(os.getenv('MATCHER_SCRATCH','/workspace/scratch'))
SOURCES={'unseen':'continuum/main/unseen/data','shift':'ongoing/sixth/shift/data','diverse':'continuum/ledger/mix'}
def source(panel):return ROOT/SOURCES[panel]/'external'
def fixture(panel,name):
    path=source(panel)
    rule_name=path/(name+'.rules')
    words=sorted(rule_name.read_text().rstrip('\n').split('\n'))
    docs=(path/(name+'.docs')).read_text().rstrip('\n').split('\n')
    assert len(set(words))==len(words)
    if not all(w and not w[0].isascii() and all(ord(c)<=65535 for c in w) and 2*sum(not c.isascii() for c in w)>=len(w) for w in words):return None
    if all(len(b)>=6 and b[0]>>4==b[3]>>4==14 for b in map(str.encode,words)):
        if len({w[0] for w in words})>=min(1024,len(words)//4) or min(len(w.encode()) for w in words)>=9:return None
    used=set()
    count=0
    for w in words:
        if not used.intersection(w):
            used.update(w)
            count+=1
            if count>=4:break
    if count<4:return None
    alphabet=set(''.join(words))
    rows=len({w[:i] for w in words for i in range(len(w))})
    size=4*rows*(1+len(alphabet))
    leads={w.encode()[0] for w in words}
    if size>2<<20 or len(leads)>3:return None
    touched=chars=rests=hits=0
    for doc in docs:
        start=next((i for i,c in enumerate(doc) if c.encode()[0] in leads),None)
        if start is None:continue
        touched+=1
        end=min((loc+len(w) for w in words if (loc:=doc.find(w))>=0),default=None)
        hits+=int(end is not None)
        prefix=doc[start:end]
        chars+=len(prefix)
        rests+=sum(c not in alphabet for c in prefix)
    return len(docs),touched,hits,chars,rests,size
if __name__=='__main__':
    print('panel category case documents touched hits scalars resets transition_bytes')
    with Path(__file__).with_name('panel.tsv').open() as f:
        for panel,group,key in csv.reader(f,delimiter='\t'):
            if panel=='core':continue
            stats=fixture(panel,key.split('/')[1])
            if stats is None:raise ValueError(f'no dense proof for {key}')
            docs,touched=stats[:2]
            assert touched=={'partial':29,'null-away':0}.get(group,docs)
            print(panel,group,key,*stats)
