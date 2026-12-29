"""Static mask14 batch routing for complete APIs, whole-fixture calls only."""
from collections import Counter, defaultdict
from itertools import combinations
from replay import O,P,pilot,read

rows=defaultdict(list)
for r in read(O/'thirteenth/coverage/documents.tsv'):
    if r['dataset'] in pilot:
        rows[r['dataset']].append(r)
assert set(rows)==pilot
totals=defaultdict(Counter)
for entry in read(P/'exposure.tsv'):
    name=entry['fixture']
    data=rows[name]
    root=O.parent/'continuum/unstable/novel/external'
    lines=(root/(name+'.rules')).read_text().splitlines()
    assert len(lines)==24 and any('~' not in t for t in lines) and any(t.isascii() for t in lines)
    # All keys in these joint dictionaries are stable lowercase. No term
    # has 8 occurrences and no three bytes can filter every spelling.
    terms=Counter(t.strip().replace('\\b','').removesuffix('{2,}').encode() for line in lines
                  for t in line.replace('~','&').replace('|','&').split('&'))
    assert len(terms)==36 and max(terms.values())<8 and len({t[0] for t in terms})>=4
    sets=list(map(set,terms))
    assert not any(all(s.intersection(test) for s in sets) for test in combinations(set.union(*sets),3))
    assert len(data)==int(entry['docs'])
    assert {int(x['doc']) for x in data}==set(range(len(data)))
    short=[x for x in data if int(x['bytes'])<384]
    batch=sum(x['nonascii_normalize_key_key_present']=='0' for x in short) if len(short)>=8 else 0
    count=Counter(docs=len(data),below384=len(short),dfa=batch,columns=len(data)-batch)
    print(name,dict(count))
    totals[name.split('-')[1]]+=count
for width,count in sorted(totals.items()):
    print(width,dict(count))
