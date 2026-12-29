"""Use only training-derived terms. Keep each held-out document set unchanged."""
import hashlib, random, sys
from pathlib import Path
D=Path(__file__).resolve().parent
src=Path(sys.argv[1]) if len(sys.argv)>1 else Path('/workspace/scratch/horizon/hold/data')
dst=D/'veto'/'external'
dst.mkdir(exist_ok=True,parents=True)
index=[]
digest=[]
plans={'id': [], 'batch': [], 'check': []}
def save(name,contents):
    (dst/name).write_bytes(contents)
    digest.append(hashlib.sha256(contents).hexdigest()+'  '+name)
for lang in ('pt','ro','sv'):
    vocab=list(dict.fromkeys(w.lower() for w in (src/f'external/{lang}-short-large.rules').read_text().splitlines() if w.isalpha()))
    assert len(vocab)>800
    for family in ('guards','repeat','choice','tail'):
        rules=[]
        for i in range(192):
            a,b,c=vocab[i],vocab[i+192],vocab[(83*i+33)%192]
            assert c != a
            rules.append(dict(guards=rf'\b{a}\b~{b}',repeat=rf'{a}{{2,}}~{c}',choice=rf'{a}|{b}~{c}',tail=rf'\b{vocab[i+560]}\b~{vocab[i+210]}')[family])
        for length in ('short','medium','long'):
            case=f'{lang}-{length}-{family}'
            docs=(src/f'external/{lang}-{length}-logic.docs').read_bytes()
            save(case+'.docs',docs)
            save(case+'.rules', ('\n'.join(rules)+'\n').encode())
            index.append(f'{case}\texpression\t{len(docs.splitlines())}\t{len(rules)}')
            for key,apis in (('id','is_match find_any'),('batch','batch_is_match batch_find_any'),('check','match_ids_into find')):
                plans[key].extend(f'external/{case}/{api}' for api in apis.split())
save('index.tsv',('\n'.join(index)+'\n').encode())
for key,cells in plans.items():
    random.Random(21470).shuffle(cells)
    (D/f'plans/veto-{key}.txt').write_text('\n'.join(cells)+'\n')
(D/'veto.sha256').write_text('\n'.join(digest)+'\n')
