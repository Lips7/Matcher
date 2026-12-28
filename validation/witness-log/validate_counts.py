from pathlib import Path
p=Path(__file__).resolve().parent/'random'/'external'
for line in (p/'index.tsv').read_text().splitlines():
 case,_,size,n=line.split('\t')
 words=(p/f'{case}.rules').read_bytes().splitlines()
 docs=(p/f'{case}.docs').read_bytes().splitlines()
 kind,expected,width=case.split('-')
 wanted={'miss':0,'uniform':1,'multi':4}[kind]
 assert len(words)==int(n)
 assert len(docs)==int(size)
 assert all(len(w)==int(width) for w in words)
 assert all(abs(len(doc)-int(expected))<=100 for doc in docs)
 counts=[sum(doc.count(w) for w in words) for doc in docs]
 assert all(actual==wanted for actual in counts),(case,counts)
 print(case,len(docs),sum(len(doc) for doc in docs),sum(counts),sep='\t')
