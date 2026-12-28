from pathlib import Path
import random,string
p=Path(__file__).parent
d=p/'data/external'
r=random.Random(20261111)
index=[]
cells=[]
for n in [24,96,144,192]:
    for family in ['random','tokens']:
        rules=(d/f'syn-{family}-{n}-front.rules').read_text().splitlines()
        for extent in ['medium','long']:
            for kind in ['zero','shifted','mixed']:
                docs=[]
                key=f'pos-{family}-{n}-{extent}-{kind}'
                for i in range(96):
                    width=r.randrange(100,600) if extent=='medium' else r.randrange(4096,5300)
                    word=r.choice(rules)
                    at=0 if kind=='zero' else r.randrange(1,max(2,17-len(word))) if kind=='shifted' else r.randrange(0,64)
                    doc=''.join(r.choices(string.ascii_letters+string.digits+'  ',k=width))
                    doc=doc[:at]+word+doc[at+len(word):]
                    assert len([w for w in rules if w in doc])==1 and doc.index(word)==at
                    docs.append(doc)
                for ext,lines in [('rules',rules),('docs',docs)]: (d/(key+'.'+ext)).write_text('\n'.join(lines)+'\n')
                cells.append('external/'+key+'/is_match\n')
                index.append(f'{key}\tliteral\t{len(docs)}\t{n}\n')
r.shuffle(cells)
with (d/'index.tsv').open('a') as f:f.writelines(index)
(p/'positions').write_text(''.join(cells))
