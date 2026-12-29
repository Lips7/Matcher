"""Finite semantic checks of bounds11, compact11 and rank11 with synthetic incidence."""
import itertools as it
from pathlib import Path
import csv

# Exhaustive sequences include equal ends, repeated expansions, late wider
# alternatives, unsorted threshold-one events and incomplete counts.
INF=2**64-1
intervals=[(s,e) for e in range(1,5) for s in range(e)]
proofs=set()
sequences=0
for length in range(5):
    for seq in it.product(intervals,repeat=length):
        for k in (1,2,3,4,5,2**32-1):
            if k>1 and any(a[1]>b[1] for a,b in zip(seq,seq[1:])):continue
            end=INF
            simple=(INF,INF)
            compact=(INF,0)
            for i,(s,e) in enumerate(seq):
                simple=min(simple,(s,e))
                if k==1:
                    compact=min(compact,(s,e));end=min(end,e)
                elif end!=INF:
                    compact=min(compact,(s,e))
                else:
                    compact=(min(compact[0],s),compact[1]+1)
                    if compact[1]==k:compact=(compact[0],e);end=e
                assert (end!=INF)==(i+1>=k)
            if length>=k:
                first=min(seq)
                kth=sorted(e for s,e in seq)[k-1]
                # Existing SegmentPosition folds the threshold end into
                # its anchor only for counted facts.
                legacy=first if k==1 else (first[0],max(first[1],kth))
                assert compact==legacy and end==kth
                proofs.add((legacy,simple,compact,end))
            else:
                assert end==INF
            sequences+=1
def emit(terms,kind):
    anchor=min(x[kind] for x in terms)
    return anchor[0],max(anchor[1],max(x[3] for x in terms))
conjunctions=0
for terms in it.product(proofs,repeat=3):
    assert emit(terms,0)==emit(terms,1)==emit(terms,2)
    conjunctions+=1
print('source sequences and thresholds',sequences,'distinct completed states',len(proofs),'three-way conjunctions',conjunctions)

# Last two fields of a 64-bit word cover nibble carry, high-bit discard
# and a final unused field. Include duplicate positives, multiple vetoes,
# facts of both signs, and shared facts across the pair of fields.
facts=range(2)
fields=[((),())]
for p in range(1,4):
    for pos in it.product(facts,repeat=p):
        for veto in ((),(0,),(1,),(0,1)):
            fields.append((pos,veto))
words=0; traces=0
for active in it.product(fields[1:],fields):
    bits=[0,0];initial=0
    for j,(pos,neg) in enumerate(active):
        if not pos:continue
        base=56+4*j
        for lane in range(len(pos),3):initial|=1<<(base+lane)
        for lane,f in enumerate(pos):bits[f]|=1<<(base+lane)
        for f in neg:bits[f]|=1<<(base+3)
    stage=[(mask<<1)&initial for mask in bits]
    assert not(stage[0]&stage[1] or (stage[0]|stage[1])&(bits[0]|bits[1]))
    for f in facts:
        assert (stage[f]>>1)&bits[f]==stage[f]>>1
        assert not (stage[f]>>1)&bits[1-f]
    for seq in it.product(facts,repeat=4):
        seen=[0,0];word=0
        for f in seq:
            seen[f]+=1
            if stage[f]:
                crosses=bool(word&stage[f]) and not bool(word&(stage[f]>>1))
                word|=stage[f]
                assert crosses==(seen[f]==2)
            if seen[f]==2:word|=bits[f]
            joined=word|initial
            for j,(pos,neg) in enumerate(active):
                expected=bool(pos) and all(seen[t]>=2 for t in pos) and not any(seen[t]>=2 for t in neg)
                assert expected==(((joined>>(56+4*j))&15)==7)
        traces+=1
    words+=1
print('adjacent field layouts',words,'rank-two update orders',traces)

# Re-read the actual maps and report both separate build predicates.
rows=(Path(__file__).resolve().parent.parent/'views/trial/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines()
pairs=dict(row.split('\t') for row in rows)
ascii_exact={chr(c):chr(c+32) for c in range(65,91)}
assert {k:v for k,v in pairs.items() if k.isascii()}==ascii_exact
assert all(not any('A'<=ch<='Z' for ch in v) for v in pairs.values())
print('raw normalization keys',len(pairs),'non-ASCII keys with ASCII results',sum(not k.isascii() and v.isascii() for k,v in pairs.items()))

samples=(Path(__file__).resolve().parent.parent/'structure/structure.txt').read_text().split('family width docs ')[1].splitlines()
reader=csv.DictReader(['family width docs '+samples[0]]+samples[1:],delimiter=' ')
print('family width approved counted crossing partial touched oldEntryBytes boundsEntryBytes compactEntryBytes')
for r in reader:
    if r['family'] not in ('case','ordinary','natural','external'):continue
    touched,ready,visits,completed,approved=(int(r[k]) for k in ('touched','true','countVisits','secondWrites','approved'))
    partial=touched-ready
    # Model the ordinary rows where all counted facts have a positive use.
    # Entries exclude the index, vector spare capacity and visitation costs.
    old=32*ready+40*(partial+completed)
    print(r['family'],r['width'],approved,visits,completed,partial,touched,old,40*touched,32*touched)
