"""Build pairs of literal conditions from guarded ordinary UD topic and exclusion terms."""
from pathlib import Path
import sys, re, random, hashlib
src=Path(sys.argv[1])/'external'
d=Path(__file__).resolve().parent
o=d/'data/external'
o.mkdir(parents=True,exist_ok=True)
records=[]
plans={'vector-first':[],'vector-all':[]}
stats=[]
for source in sorted(src.glob('*-short-topics.rules')):
    lang=source.name.split('-')[0]
    terms={}
    for kind in ['topics','exceptions']:
        rules=(src/(lang+'-short-'+kind+'.rules')).read_text()
        for term in re.split('[~&\n]',rules):
            term=term.replace('\\b','')
            if term.isalpha() and term.isascii() and 4<=len(term)<=64:terms[term]=None
    terms=list(terms)
    assert len(terms)>=96,(lang,len(terms))
    for n in [24,64,96,128]:
        assert len(terms)>=n
        rules=[f'\\b{terms[i]}\\b&{terms[i+1]}' for i in range(0,n,2)]
        for size in ['short','medium','long']:
            docs=(src/(lang+'-'+size+'-topics.docs')).read_text()
            case=f'{lang}-{size}-terms{n}'
            (o/(case+'.rules')).write_text('\n'.join(rules)+'\n')
            (o/(case+'.docs')).write_text(docs)
            records.append(f'{case}\texpression\t{len(docs.splitlines())}\t{len(rules)}')
            for api in ['find','is_match','match_ids_into','find_all_into']:
                p='vector-first' if api in {'find','is_match'} else 'vector-all'
                plans[p].append(f'external/{case}/{api}')
(o/'index.tsv').write_text('\n'.join(records)+'\n')
for name, rows in plans.items():
    random.Random(103982).shuffle(rows)
    (d/'plans').mkdir(exist_ok=True)
    (d/'plans'/(name+'.txt')).write_text('\n'.join(rows)+'\n')
print(len(records),len(plans['vector-first']),len(plans['vector-all']))
