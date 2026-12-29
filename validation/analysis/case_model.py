"""Fixture parsing and byte automata for the case-variety offline analysis."""
from pathlib import Path
from argparse import ArgumentParser
from collections import deque
import re

def inputs(description):
    p=ArgumentParser(description=description)
    p.add_argument('--repo',type=Path,default=Path('/workspace/Matcher'))
    p.add_argument('--novel',type=Path,default=Path('/workspace/scratch/continuum/unstable/novel'))
    args=p.parse_args()
    m=dict(s.split('\t',1) for s in (args.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if s)
    def norm(t):
        return ''.join(m.get(c,c) for c in t)
    assert all(m.values()) and all(m.get(chr(c),chr(c))==chr(c).lower() for c in range(128))
    return args,m,norm

def find_key(b):return b+32 if 65<=b<=90 else b
def words(line):
    for part in re.split('[~&|]',line):
        term=re.sub(r'\{2,\}$','',part).removeprefix(r'\b').removesuffix(r'\b')
        assert term and not any(c in term for c in '{}\\')
        yield term
def folded_eligible(keys):
    # The byte DFA budgets easily hold the measured dictionaries.
    return (len(keys)>=4 and all(re.search('[a-z]',k) and not re.search('[A-Z]',k) for k in keys)
            and (len(keys)>64 or sum(len(k.encode()) for k in keys)<=512)
            and len({k[0] for k in keys if k[0].isascii()})>=4)
class AC:
    def __init__(self,keys):
        edges=[{}];out=[[]];self.letters=set()
        for key,token in keys:
            state=0
            for x in key:
                self.letters.add(x)
                if x not in edges[state]:
                    edges[state][x]=len(edges);edges.append({});out.append([])
                state=edges[state][x]
            out[state].append(token)
        assert 0 not in self.letters
        queue=deque(edges[0].values());fail=[0]*len(edges);order=[0]
        while queue:
            u=queue.popleft();order.append(u)
            out[u]+=out[fail[u]]
            for x,v in edges[u].items():
                f=fail[u]
                while f and x not in edges[f]:f=fail[f]
                fail[v]=edges[f].get(x,0);queue.append(v)
        self.edges,self.out,self.order,self.fail=edges,out,order,fail
    def complete(self,labels):
        self.rows=[[0]*len(labels) for _ in self.order]
        for u in self.order:
            fallback=self.rows[self.fail[u]];edges=self.edges[u]
            self.rows[u]=[edges.get(x,fallback[i]) for i,x in enumerate(labels)]
    def events(self,data):
        state=0
        for pos,x in enumerate(data,1):
            while state and x not in self.edges[state]:state=self.fail[state]
            state=self.edges[state].get(x,0)
            for token in self.out[state]:yield pos,token
