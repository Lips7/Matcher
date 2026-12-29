"""Sensitivity of the byte-gate counts to the earlier remapped scalar path."""
from routes import *
print('name docs raw_at_least_384 projected_at_least_384 scalar_candidates projection_possible')
for family,sets in [('natural',['ru-long-tail128','el-long-tail128','ko-long-tail512','ko-medium-head2048','ko-medium-tail512','ko-medium-tail2048','el-medium-tail2048']),('novel',['ru-medium-case512','el-medium-case512'])]:
    path=scratch/roots[family]/'external'
    for name in sets:
        docs=(path/(name+'.docs')).read_text().splitlines()
        raw=(path/(name+'.rules')).read_text().splitlines()
        symbols=set(''.join(w.replace(r'\b','').removesuffix('{2,}').translate(table) for rule in raw for w in re.split('[~&|]',rule)))
        def needs_scalar_cut(char):
            out=char.translate(table)
            if out and symbols.isdisjoint(out): return False
            return len(out.encode())!=len(char.encode()) or len(out)!=1
        small=[d for d in docs if len(d.encode())<384]
        print(name,len(docs),len(docs)-len(small),sum(len(d.translate(table).encode())>=384 for d in docs),len(small),sum(any(map(needs_scalar_cut,d)) for d in small))
