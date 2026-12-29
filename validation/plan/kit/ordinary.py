"""Independent repeated conditions to run against the original held-out text sizes.

The harness alternates raw and normalized expressions. Each family has different
head sharing, sizes and operators. No inspection of the test labels is needed.
"""
from pathlib import Path
import hashlib,random
d=Path(__file__).resolve().parent
flow=d.parent.parent/'flow'
root=d/'ordinary'/'external'; root.mkdir(exist_ok=True,parents=True)
cells=[]; index=[]; checks=[]
def write(p,data):
    p.write_bytes(data)
    checks.append(hashlib.sha256(data).hexdigest()+'  '+p.name)
for lang in 'de es en fr it nl'.split():
    base=(flow/('data' if lang in ('de','es','en') else 'confirm-log/work/data'))/'external'
    words=list(dict.fromkeys(w.lower() for w in (base/(lang+'-short-large.rules')).read_text().splitlines() if w.lower().isalpha()))
    plain=[w for w in words if w.isascii()]
    # raw and normalized topics have disjoint shared terms.
    topics=[rf'\b{plain[2*(i//24)+i%2]}\b&{plain[16+i]}' for i in range(96)]
    # raw and normalized share exceptions, independent positive terms.
    exceptions=[rf'\b{plain[32+i]}\b~{plain[i//12]}' for i in range(192)]
    # shared alternatives in both scopes, with independent conditions.
    choices=[f'{plain[(i//20)*2]}|{plain[(i//20)*2+1]}&{plain[48+i]}' for i in range(400)]
    # Include learned non-ASCII spellings in the normalized scope.
    localized=[]
    for i in range(128):
        w=plain if not i%2 else words
        guard=rf'\b{w[i//16]}\b'
        keyword=w[32+i+512*(i%2)]
        localized.append(guard+('~' if i%4<2 else '&')+keyword)
    for family,rules in [('topics',topics),('exceptions',exceptions),('choices',choices),('localized',localized)]:
        assert len(rules)==len(set(rules)),(lang,family)
        for shape in ('short','medium','long'):
            docs=(base/f'{lang}-{shape}-mixed.docs').read_bytes()
            name=f'{lang}-{shape}-{family}'
            write(root/f'{name}.docs',docs)
            write(root/f'{name}.rules',('\n'.join(rules)+'\n').encode())
            index.append(f'{name}\tmixed\t{len(docs.splitlines())}\t{len(rules)}')
            for api in ('is_match','find','match_ids_into','find_all_into'):
                cells.append(f'external/{name}/{api}')
write(root/'index.tsv',('\n'.join(index)+'\n').encode())
random.Random(125).shuffle(cells)
(d/'ordinary.txt').write_text('\n'.join(cells)+'\n')
(d/'ordinary.sha256').write_text('\n'.join(checks)+'\n')
