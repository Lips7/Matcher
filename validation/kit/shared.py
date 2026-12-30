"""Build a separate support-language panel and two diagnostic panels."""
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
import random, re, sys
data=Path(sys.argv[1])/'external'
data.mkdir(parents=True,exist_ok=True)
original=Path(sys.argv[2])/'external'
plans=defaultdict(list)
index=[]
digest=[]
apis=['batch_find','batch_match_ids','batch_find_all']
def case(panel,name,docs,rules,mode='expression'):
    assert len(set(rules))==len(rules)
    assert all(0<len(x.encode())<384 for x in docs)
    for ext,lines in [('docs',docs),('rules',rules)]:
        file=data/(name+'.'+ext)
        file.write_bytes(('\n'.join(lines)+'\n').encode())
        digest.append(sha256(file.read_bytes()).hexdigest()+'  '+file.name)
    index.append(f'{name}\t{mode}\t{len(docs)}\t{len(rules)}\n')
    plans[panel]+=[f'external/{name}/{a}' for a in apis]

# Exact stress case, independently vary row length, repetition and burstiness.
def stress(n):
    return [f'a|d{i:03}&e{i:03}' if i%2 else f'a|b{i:03}&c{i:03}' for i in range(n)]
for n in [8,32,128,512]:
    case('repeat',f'fan-constant-many{n}', ['a   '*24]*32,stress(n))
for n in [1,3,8,16,25]:
    case('repeat',f'fan-repeat-count{n}',[('a   '*n).ljust(100)]*32,stress(128))
case('repeat','fan-burst-sparse',['a   '*24 if i%16==0 else 'normal delivery'.replace('a','b') for i in range(64)],stress(128))

# Use ordinary two-word topics for unshared conditions.
adjs='monthly annual current pending overdue shared incorrect missing recent rejected duplicate partial electronic verified prior scheduled'.split()
topics='statement transfer receipt invoice refund balance transaction withdrawal deposit charge order payment request delivery subscription contract'.split()
actions='amend cancel confirm reverse remove inspect review verify approve reject request explain report dispute update submit'.split()
pairs=[a+' '+t for a in adjs for t in topics]
needs=[a+' '+t for t in topics for a in actions]
def rules(n,heads,style=''):
    def rule(i):
        x=heads[i%len(heads)]
        if style=='guard':x=rf'\b{x}\b'
        if style=='same':return f'{x}&{needs[i]}'
        count='{2,}' if style=='count' else ''
        return f'{x}|{pairs[i]}{count}&{needs[i]}'
    return [rule(i) for i in range(n)]
templates=[
    'How can I pay the invoice today?',
    'I can pay by card but the pay button has disappeared.',
    'I hit pay twice and now I see a duplicate charge. Will I have to pay again?',
    'The app asks me to pay the transfer fee. Where can I pay it?',
    'No payments are showing on my account. Please send a monthly statement.',
    'Can you help me change my address?',
    'Please review payment details before I pay and explain why the pay option is disabled.',
    'My card says pay later. Can I pay now and pay the rest next month?',
    'I need to cancel my scheduled transfer.',
    'Can you confirm payment? I tried to pay yesterday, but my payment is missing.',
    'Should I pay the current balance or pay the next statement?',
    'I paid the deposit. Why does my account still say pay now?',
    'Please verify payment and confirm the pay date.',
    'How can I contact support?',
    'Please confirm statement and help me pay the new amount.',
    'I tried to pay the deposit twice. Can you reverse payment now?',
]
support=[f'{x} Ref {1000+i}.' for i in range(4) for x in templates]
for n in [4,8,32,128,256]:
    case('support',f'pay-volume-fan{n}',support,rules(n,['pay']))
for style in ['guard','same','count']:
    case('support',f'pay-policy-{style}',support,rules(128,['pay'],style))
case('support','pay-policy-mixed',support,rules(128,['pay']),'mixed')
for k in [2,8,16,32]:
    case('support',f'pay-share-roots{k}',support,rules(128,['pay','card','order','rate',*topics,*actions][:k]))
case('support','pay-sharing-overlap',support,rules(128,['pay','ay','payment','ment']))

# Original short rows, unchanged and unfiltered. Auxiliary terms come from
# the existing larger dictionary for each language.
for lang,common,overlap in [('en','the',['he','the','in','er']),('de','in',['in','ein','en','der']),('es','de',['de','del','el','la'])]:
    docs=(original/f'{lang}-short-case512.docs').read_text().splitlines()
    words=(original/f'{lang}-short-case512.rules').read_text().replace(r'\b',' ')
    words=list(dict.fromkeys(w for w in re.findall(r'[^\W\d_]+',words) if len(w)>=3 and w not in overlap))
    assert len(words)>=256
    for style,n,roots in [('broad',128,[common]),('modest',16,[common]),('overlap',128,overlap),('spread',128,[common,*words[256:271]])]:
        rs=[f'{roots[i%len(roots)]}|{words[i]}&{words[128+i]}' for i in range(n)]
        case('real',f'{lang}-short-{style}',docs,rs)

# Small dictionaries that can terminate on a prefix.
for n in [4,8,16]:
    terms=['ab','cd','ef','gh','ij','kl','mn','op','qr','st','uv','wx','yz','za','bc','de','fg','hi','jk','lm','no','pq','rs','tu','vw','xy','zz','bb','gg','ll','rr','ss'][:2*n]
    rs=[a+'&'+b for a,b in zip(terms[::2],terms[1::2])]
    hot=''.join(terms)
    for count in [32,346]:
        if count<len(hot):continue
        suffix='x'*(count-len(hot))
        for shape,doc in [('prefix',hot+suffix),('tail',suffix+hot),('none','x'*count)]:
            case('small',f'bit-{shape}-n{n}b{count}',[doc]*32,rs)
for n in [4,8]:
    rs=['pay&fee','card&due','ask&cost','pin&date','pay&due','fee&cost','card&pin','due&date'][:n]
    hot='Please ask how to pay the fee and card cost by the due date with a pin.'
    tail=' Can the account owner also update the next scheduled debit online?'
    case('small',f'pay-early-n{n}',[hot+tail*(i%5) for i in range(32)],rs)
    case('small',f'pay-varied-n{n}',support,rs)

(data/'index.tsv').write_text(''.join(index))
out=data.parent
(out/'plans').mkdir(exist_ok=True)
for panel,cells in plans.items():
    random.Random(711).shuffle(cells)
    (out/'plans'/f'{panel}.txt').write_text('\n'.join(cells)+'\n')
    print(panel,len(cells))
(out/'fixtures.sha256').write_text('\n'.join(digest)+'\n')
