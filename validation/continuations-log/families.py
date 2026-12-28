from random import Random
from pathlib import Path
import sys
out=Path(__file__).parent
root=out/'fixtures'/'external'
root.mkdir(parents=True,exist_ok=True)
rnd=Random(8547137)
groups={}
cases=[]
def emit(name,rules,docs,group):
    assert len(rules) == len(set(rules))
    assert len(docs) == len(set(docs))
    for ext,items in [('rules',rules), ('docs',docs)]:
        (root/f'{name}.{ext}').write_text(''.join(x+'\n' for x in items))
    cases.append(f'{name}\texpression\t{len(docs)}\t{len(rules)}\n')
    groups.setdefault(group,[]).append(name)

def noise(length,dense):
    return ''.join(rnd.choices('a#b#c#' if dense else 'vwxyz',k=max(0,length)))
for family,words in [
    ('pair',['ap','bun']),
    ('triple',['ark','bon','cut']),
    ('rewind',['áxi','áye']),
    ('overlap',['ace','ce']),
    ('extended',['abstract','boundary']),
    ('long',['a'+'j'*19,'b'+'q'*17]),
]:
    for shape in ('front','immediate','cross','short','late','partial','miss','sparse','repeat'):
        docs=[]
        for i in range(32):
            n=(40+i*2 if shape=='short' else 512+i*9 if i%2 else 4096+i*31)
            empty=noise(n,shape not in ('sparse','front'))
            first=words[0]
            rest='.'.join(words[1:])
            if shape in ('front','immediate','short'):
                prefix=noise(i%4,False)+first+'.'+rest+' '
            elif shape=='cross':
                prefix=first+'.'+noise(10+i%10-len(first),True)+rest+' '
            elif shape=='repeat':
                prefix=('.'.join(words)+' ')*(n//(sum(map(len,words))+len(words))-2)
            elif shape=='partial': prefix=first+'.'
            elif shape=='late': prefix=first+'.'+empty+rest
            else: prefix=''
            docs.append(prefix+empty[:max(0,n-len(prefix))])
        emit(f'join-{family}-{shape}', ['&'.join(words)],docs,'family')
for count in (4,16,48):
    words=[['a'+f'{i:02}x','b'+f'{i:02}y'] for i in range(count)]
    for shape in ('front','immediate','cross','short','late','partial','miss','sparse','repeat'):
        docs=[]
        for i in range(32):
            n=(42+i*2 if shape=='short' else 512+i*9 if i%2 else 4096+i*31)
            empty=noise(n,shape not in ('sparse','front'))
            first,rest=rnd.choice(words)
            if shape in ('front','immediate','short'): prefix=noise(i%4,False)+first+'.'+rest+' '
            elif shape=='cross': prefix=first+'.'+noise(5+i%10,True)+rest+' '
            elif shape=='repeat': prefix=''.join('.'.join(rnd.choice(words))+' ' for _ in range(n//10-2))
            elif shape=='partial': prefix=first+'.'
            elif shape=='late': prefix=first+'.'+empty+rest
            else: prefix=''
            docs.append(prefix+empty[:max(0,n-len(prefix))])
        emit(f'multi-{count}-{shape}', ['&'.join(pair) for pair in words],docs,'proof')
(root/'index.tsv').write_text(''.join(cases))
for label,names in groups.items():
    rows=[f'external/{name}/{api}\n' for name in names for api in ('is_match','match_ids_into','find')]
    rnd.shuffle(rows)
    (out/f'{label}.txt').write_text(''.join(rows))
