from pathlib import Path
import importlib.util,sys,hashlib
p=Path(__file__).resolve().parent
base=Path(sys.argv[2]) if len(sys.argv)>2 else p.parent/'label-fixed'
spec=importlib.util.spec_from_file_location('corpus',base/'kit/generate.py')
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
import gzip
classes=gzip.decompress((p/'classes.bin.gz').read_bytes())
assert len(classes)==0x110000
def occurrence(view,key,guard=False):
    text,spans=view
    def w(i):return 0<=i<len(text) and classes[ord(text[i])]
    at=text.find(key)
    while at>=0:
        j=at+len(key)
        if not guard or not (w(at) and w(at-1) or w(j-1) and w(j)):return spans[at][0],spans[j-1][1]
        at=text.find(key,at+1)
m.first=occurrence
mapping=dict(line.split('\t',1) for line in (Path(sys.argv[1])/'matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
print((base/'reference.tsv').read_text().splitlines()[0])
for line in (base/'data/external/index.tsv').read_text().splitlines():
    name,_,nd,nr=line.split('\t')
    doc,rul=[base/'data/external'/(name+suffix) for suffix in ['.docs','.rules']]
    text=doc.read_text().rstrip('\n').split('\n')
    rules=rul.read_text().splitlines()
    assert (len(text),len(rules))==(int(nd),int(nr))
    checked=m.check_case(rules,text,mapping)
    print('external/'+name,nd,*checked,*(hashlib.sha256(path.read_bytes()).hexdigest() for path in (rul,doc)),sep='\t',flush=True)
