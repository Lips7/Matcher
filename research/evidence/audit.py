"""Tie the saved operation counts to the source panel and per-word Rust oracle."""
from collections import Counter
from pathlib import Path
from hashlib import sha256
import csv
import sys

repo, panel, oracle = map(Path, sys.argv[1:])
root = Path(__file__).resolve().parent

def digest(p):
    return sha256(p.read_bytes()).hexdigest()
def rows(p):
    return {r['name']: r for r in csv.DictReader(p.open(),delimiter='\t')}

norm = repo/'matcher_rs/process_map/NORMALIZE.txt'
for p in (norm, panel/'source.tsv',panel/'cross.tsv',panel/'generated.sha256',oracle):
    print(p.name,digest(p))
data = panel/'data/external'
for line in (panel/'generated.sha256').read_text().splitlines():
    hash_, filename = line.split('  ')
    assert digest(data/filename)==hash_,filename
mapping = str.maketrans(dict(line.split('\t',1) for line in norm.read_text().split('\n') if line))
proof = rows(oracle)
ready, exposure = rows(root/'ready.tsv'), rows(root/'exposure.tsv')
assert len(proof)==576 and len(ready)==len(exposure)==144 and set(ready)==set(exposure)

forms = Counter()
alias_cost = Counter()
scores = Counter()
for name,r in ready.items():
    e = exposure[name]
    def record(kind):
        p = proof[name+'-'+kind]
        assert p['rows']==r['docs']==e['docs']
        return p
    raw,expr,norm,mix = map(record,['literal','expression','normalize','mixed'])
    assert all(raw[k]==expr[k] for k in raw if k not in ('name','variant'))
    assert mix['ids']==e['outputs'] and norm['ids']==r['norm_out']
    assert r['avoided']==e['norm_nonstream'] and r['mixed_identity']==e['identity']
    if r['form']=='project':
        assert r['active_positive']==norm['hits']
    scores['raw_outputs']+=int(raw['ids'])
    scores['mixed_outputs']+=int(mix['ids'])
    scores['norm_outputs']+=int(norm['ids'])
    if e['length']!='short': continue
    words=(data/(name+'-mixed.rules')).read_text().splitlines()
    keys = [w.translate(mapping).encode() for w in words]
    unique = sorted(set(keys))
    assert len(words)-len(unique)==int(e['aliases'])
    if e['form']=='fallback':
        forms['fallback']+=1
        continue
    # Width classes use the next power of two in the planner.
    classes = len(set(b''.join(unique)))+1
    assert classes<=256
    width=1 << (classes-1).bit_length()
    states=len({k[:i] for k in unique for i in range(len(k)+1)})
    cost=states*width*4
    if e['form']=='ascii-fold':
        assert cost<=10*1024**2
        assert len(keys)==len(unique)
        forms['ascii_dfa']+=1
    elif unique[0][0]>=128 and cost<=1024**2:
        forms['small_dense']+=1
    else:
        forms['ordinary_plan']+=1
    # Array payload for the x86_64 representations used here.
    # Excludes allocator overhead, layout padding outside each slice, and search tables.
    offsets = (len(unique)+1)*8
    postings = len(keys)*24
    raw_payload = sum(len(w.encode()) for w in words[::2])
    alias_cost.update(offsets=offsets,postings=postings,raw_payload=raw_payload,
                      extra_patterns=len(keys)-len(unique),patterns=len(keys))
print('oracle',len(proof),'comparisons across four contracts',len(ready),dict(scores))
print('mixed shape',dict(forms))
print('mixed payload',dict(alias_cost))
