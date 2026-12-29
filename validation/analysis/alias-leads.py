from pathlib import Path
import sys,re
src=Path(sys.argv[1]);repo=Path(sys.argv[2])
trans=dict(s.split('\t',1) for s in (repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if s)
def leads(s):
    return {k.encode()[0]for k in s}
def codes(ids):return '+'.join(f'{i:02x}'for i in sorted(ids))
print('family original extra-crossing extra-start extra-outputs')
for lang in ['ar','he','hi']:
 for path in sorted(src.glob(lang+'-short-*.rules')):
    terms=[]
    for i,r in enumerate(path.read_text().splitlines()):
        for term in re.split(r'[&~]',r):
            term=re.sub(r'\{[0-9,]+\}$','',term).removeprefix(r'\b').removesuffix(r'\b')
            if i%2:term=''.join(trans.get(c,c)for c in term)
            terms.append(term)
    starts={t[0] for t in terms};syms=set(''.join(terms));l=leads(starts)
    def additions(chars):return leads(k for k,v in trans.items()if not chars.isdisjoint(v))-l
    extra=additions(starts)
    print(path.stem,codes(l),codes(additions(syms)),codes(extra),len(extra|l))
