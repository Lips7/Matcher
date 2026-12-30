"""Small deterministic differential of the positional proof and a direct literal walk."""
from model import parse,fold,norm,approve,Counter,Machine,make_index,document,simulate
from collections import defaultdict
import itertools

def exact(text,facts,rules):
    # Original for even rows, scalar-mapped for odd rows. No DFA,
    # joint output order, sharing table or projected byte walk.
    view=text.translate(fold)
    source=[i for i,ch in enumerate(text) for _ in norm.get(ch,ch)]
    true={}
    for i,(raw,n,alts) in enumerate(facts):
        hay=text if raw else view
        loc=[]
        for k,guard in alts:
            for u in range(len(hay)-len(k)+1):
                if not hay.startswith(k,u):continue
                v=u+len(k)
                if not approve(hay,u,v,guard):continue
                loc.append((u,v) if raw else (source[u],source[v-1]+1))
        if len(loc)>=n:
            true[i]=min(loc),sorted(v for u,v in loc)[n-1]
    answer=None
    for ident,(required,vetoes) in enumerate(rules):
        if not all(f in true for f in required) or any(f in true for f in vetoes):continue
        a,b=min(true[f][0] for f in required)
        score=(a,max([b]+[true[f][1] for f in required]),ident)
        if answer is None or score<answer:answer=score
    return answer

def main():
    cases=[
        ([r'\bA\b~b',r'\ba\b~A','aa{2,}','a{2,}','Aa&b','bab|b','ba~bb','bb~aa'],list('aAb ')),
        (['ß~S',r'\bs\b','S&ß','s{2,}','SS{2,}','ss&x','x~sss','xs|s'],list('sSßx')),
        (['f~ﬃ','f{2,}','ﬃ&x','ffix|i','iffi{2,}','f~x','xi~iffi','if&x'],list('fxiﬃ')),
        (['a&x','b&y','c&z','d~e','e{2,}','abc~d','abcd&b','bc|xa'],list('abcde')),
    ]
    for examples,alphabet in cases:
        groups,facts,rules=parse(examples)
        m=Machine(groups)
        make_index(m,facts,rules)
        assert m.action[0][0]
        counts=Counter()
        for chars in itertools.product(alphabet,repeat=5):
            t=''.join(chars)
            d=document(m,t)
            assert exact(t,facts,rules)==d[2]
            counts+=simulate(m,t,d,1,4)
        print(*(counts[x] for x in ['docs','wins','heads','reports','proved','empty','fallback','probes','state_steps','multi_links']))
if __name__=='__main__':main()
