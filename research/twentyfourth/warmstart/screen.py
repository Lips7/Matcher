"""Potential overlap savings, without assuming every machine takes these routes."""
from collections import Counter, defaultdict
import inputs as plan
from inputs import here
selected=plan.calls()

def corpus():
    for fam,name,nd,nw,_,rule_path,docs_path in plan.names():
        rules=rule_path.read_text().splitlines()
        docs=docs_path.read_text().splitlines()
        assert len(rules)==nw and len(docs)==nd
        keys=[k.encode() for k in plan.dictionary(rules)]
        folded=(len(keys)>=4 and all(any(97<=b<=122 for b in k) and k.lower()==k for k in keys)
                and (len(keys)>64 or sum(map(len,keys))<=512)
                and len({k[0] for k in keys if k[:1].isascii()})>=4)
        if folded:
            yield fam,name,('short' if '-short-' in name else 'medium'),keys,docs

def slot(d,bits):
    if bits==0:return d
    return (((int.from_bytes(d,'little')|0x20202020)*0x9e3779b1)&0xffffffff)>>(32-bits)
def depths(keys,bits,before):
    table=Counter()
    for word in keys:
        for i in range(len(word)-3):
            s=slot(word[i:i+4],bits)
            table[s]=max(table[s],i+before)
    return table
def stride(data,old,bits,before,table):
    q=(len(data)+before-3)//4
    margins=[table[slot(data[i*q-before:i*q-before+4],bits)] for i in (1,2,3)]
    binary=q if not any(margins) else old
    dynamic=max(old,q-max((x+i-1)//i for i,x in enumerate(margins,1)))
    return max(old,binary),dynamic

def main():
    totals=defaultdict(Counter)
    print('name keys maxlen CG_Calls model_calls old_advances extra selected probes (on complete scans) saved%')
    tests=[(bits,before) for bits in [0,10,12,14] for before in [0,1]]
    labels=[str(q)+str(b)+suffix for q,b in tests for suffix in ['b','d']]
    for fam,name,width,keys,docs in corpus():
        m=max(map(len,keys))
        model=[text.translate(plan.fold).encode() for text in docs]
        considered=[d for d in model if len(d)>=64 and len(d)//4>=m and len(d)<384 and (len(d)<128 or m>len(d)//12)]
        c=Counter(fixtures=1,total=len(docs),docs=len(considered),m=m)
        if considered:
            tables={(bits,before):depths(keys,bits,before) for bits,before in tests}
            for data in considered:
                n=len(data)
                old=(n-m+1)//4
                width_old=n-3*old
                c.update(old=width_old*4,extra=width_old*4-n,bytes=n)
                for bits,before in tests:
                    binary,dynamic=stride(data,old,bits,before,tables[bits,before])
                    c[str(bits)+str(before)+'b']+=12*(binary-old)
                    c[str(bits)+str(before)+'d']+=12*(dynamic-old)
        if name in selected:
            print(name,len(keys),m,selected[name],round(len(considered)/len(docs),4),c['old'],c['extra'],c['docs']*3,*(f'{c[k]/c["old"]:.2%}' for k in labels))
        tag='case' if fam=='case' else fam if fam in ('books','vocab') else 'other'
        size='all' if tag!='case' else name.split('-')[-1]
        for k in [size] if size=='all' else [size,'all']:
            totals[tag,k,width].update(c)
    fields='fixtures total docs old extra bytes'.split()
    print('tag size width',*fields,*labels)
    for row,c in sorted(totals.items()):
        print(*row,*(c[k] for k in fields),*(f'{c[k]/max(1,c["old"]):.2%}' for k in labels))
if __name__=='__main__':main()
