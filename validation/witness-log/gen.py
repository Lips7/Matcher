from pathlib import Path
from random import Random
import string
p=Path(__file__).parent
out = p/'data/external'
r=Random(20261225)
abc=string.ascii_letters+string.digits
cells=[]
specs=[]
for n in [24,64,96,144,192]:
    for family in ['random','prefix','tokens']:
        # Random words, realistic alpha-initial identifiers and technical prefixes.
        def term():
            s=''.join(r.choices(abc,k=r.randrange(6,17)))
            if family=='prefix':return 'status-' + s
            if family=='tokens': return ''.join(r.choices(string.ascii_lowercase,k=r.randrange(4,9)))+'!'
            return s
        rules = [term() for _ in range(n)]
        for shape in ['front','near','tail','miss','alias','middle']:
            case=f'syn-{family}-{n}-{shape}'
            docs=[]
            for j in range(64):
                length = r.randrange(4097, 8192) if j%2 else r.randrange(350,1700)
                def text():
                    if shape=='alias':
                        return ' '.join(r.choice(rules)[:-1]+'?' for _ in range(length//4))
                    if family=='tokens':
                        return ' '.join(''.join(r.choices(string.ascii_lowercase,k=r.randrange(2,10))) for _ in range(length//3))
                    if family=='prefix':
                        return ' '.join(term() for _ in range(length//8))
                    return ''.join(r.choices(abc,k=length))
                doc = text()[:length]
                word = r.choice(rules)
                pos = dict(front=0,near=r.randrange(16,112),tail=length-len(word),middle=r.randrange(length-len(word)+1))
                if shape in pos:
                    at = pos[shape]
                    doc=doc[:at]+word+doc[at+len(word):]
                hits = [(doc.find(w),w) for w in rules if w in doc]
                assert len(hits)==int(shape in pos), (case,len(hits))
                docs.append(doc)
            for suffix,src in [('rules',rules), ('docs',docs)]:
                (out/f'{case}.{suffix}').write_text('\n'.join(src)+'\n')
            specs.append(f'{case}\tliteral\t{len(docs)}\t{n}\n')
            cells.append('external/'+case+'/is_match\n')
r.shuffle(cells)
(p/'synthetic').write_text(''.join(cells))
with open(out/'index.tsv','a') as stream:
    stream.writelines(specs)
