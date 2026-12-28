"""Independent raw and mixed dictionaries on repacked held-out documents."""
from pathlib import Path
import hashlib,random
e=Path(__file__).resolve().parent
flow=e.parent.parent/'flow'
root=e/'variety'/'external'; root.mkdir(exist_ok=True,parents=True)
controls=[]; index=[]; checks=[]; cells=[]; findany=[]
def write(p,data):
    p.write_bytes(data)
    checks.append(hashlib.sha256(data).hexdigest()+'  '+p.name)
for lang in ['de','en','fr']:
    base=(flow/('data' if lang in ('de','en') else 'confirm-log/work/data'))/'external'
    words=list(dict.fromkeys(w.lower() for w in (base/(lang+'-short-large.rules')).read_text().splitlines() if w.lower().isalpha() and w.isascii()))
    docs=(base/(lang+'-long-mixed.docs')).read_text().splitlines()
    positive=[f'{words[2*(i//10)]}|{words[2*(i//10)+1]}&{words[24+i]}' for i in range(100)]
    counted=[rf'\b{words[2*(i//10)]}\b{{2,}}&{words[16+i]}'+('~'+words[240+i] if i%3==0 else '') for i in range(80)]
    negative=[rf'\b{words[32+i]}\b~{words[2*(i//12)]}' for i in range(96)]
    rare=[rf'\b{words[512+2*(i//12)]}\b&{words[1024+i]}' for i in range(96)]
    for target in [171,256,350,768,1536,3072,7200]:
        pack=[]; pending=[]
        for token in ' '.join(docs).split():
            pending.append(token)
            if len(' '.join(pending).encode())>=target:
                pack.append(' '.join(pending))
                pending.clear()
                if len(pack)>=48:break
        assert len(pack)>=5
        for kind,family,rules in [('expression','raw',positive),('mixed','positive',positive),('mixed','counted',counted),('mixed','negative',negative),('mixed','rare',rare)]:
            name=f'{lang}-{target}-{family}'
            write(root/f'{name}.docs',('\n'.join(pack)+'\n').encode())
            write(root/f'{name}.rules',('\n'.join(rules)+'\n').encode())
            index.append(f'{name}\t{kind}\t{len(pack)}\t{len(rules)}')
            cells.append(f'external/{name}/is_match')
            if target in (256,768,3072):
                findany.append(f'external/{name}/find_any')
                if family in ('positive','counted'):
                    for api in ('match_ids_into','find','find_all_into'):
                        controls.append(f'external/{name}/{api}')
write(root/'index.tsv',('\n'.join(index)+'\n').encode())
for name,rows in [('variety',cells),('varietyctrl',controls),('varietyany',findany)]:
    random.Random(295).shuffle(rows)
    (e/f'{name}.txt').write_text('\n'.join(rows)+'\n')
(e/'variety.sha256').write_text('\n'.join(checks)+'\n')
