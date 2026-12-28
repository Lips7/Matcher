from pathlib import Path
from hashlib import sha256
import random
root=Path(__file__).parent;h=root.parents[1];f=h.parent/'flow'
out=root/'extra/external';out.mkdir(exist_ok=True,parents=True)
checks=[];index=[];cells=[]
for lang in 'de en es fr nl it'.split():
    d=(f/('data' if lang in ('de','en','es') else 'confirm-log/work/data'))/'external'
    words=list(dict.fromkeys(w.lower() for w in (d/(lang+'-short-large.rules')).read_text().splitlines() if w.isalpha()))
    for label,op,base in [('topics','&',500),('specific','&',2000),('three','&',1600)]:
        rules=[words[base+i//32]+op+words[16+base+i]+('&'+words[base+8+i%8] if label=='three' else '') for i in range(256)]
        if op=='&': rules=[r+'~'+words[3072+i] if i%4==0 else r for i,r in enumerate(rules)]
        for size in ['medium','long']:
            docs=(d/(lang+'-'+size+'-logic.docs')).read_bytes()
            case=f'{lang}-{size}-{label}'
            index.append(f'{case}\texpression\t{len(docs.splitlines())}\t{len(rules)}')
            for ext,b in [('rules',('\n'.join(rules)+'\n').encode()),('docs',docs)]:
                (out/(case+'.'+ext)).write_bytes(b)
                checks.append(sha256(b).hexdigest()+'  '+case+'.'+ext)
            for api in ['is_match','find_any']:cells.append('external/'+case+'/'+api)
(out/'index.tsv').write_text('\n'.join(index)+'\n')
(root/'extra.sha256').write_text('\n'.join(checks)+'\n')
random.Random(997).shuffle(cells)
(h/'plans/anchor-extra.txt').write_text('\n'.join(cells)+'\n')
