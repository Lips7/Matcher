"""Generate independent alphabets and clustered or scattered probe controls."""
from pathlib import Path
from random import Random
from sys import argv
r=Random(0x825AB0)
cases=[]
root=Path(argv[1])/'external'
root.mkdir(exist_ok=True,parents=True)
def emit(name,rules,docs):
 assert len(set(rules))==len(rules)
 assert len(set(docs))==len(docs)
 for ext,content in [('docs',docs),('rules',rules)]:
  (root/f'{name}.{ext}').write_text(''.join(x+'\n' for x in content))
 cases.append((name,'literal',str(len(docs)),str(len(rules))))
def word(alphabet):
 return ''.join(r.choices(alphabet,k=r.randint(4,9)))
for script,alphabet in [('greek','αβγδεζηθικλμνξοπρστυφχψω'),('hebrew','אבגדהוזחטיכלמנסעפצקרשת'),('arabic','ابتثجحخدذرزسشصضطظعغفقكلمنهوي'),('latin','abcdefghijklmnopqrstuvwxyz')]:
 for size in [24,88]:
  rules=[word(alphabet) for _ in range(size)]
  for kind,count in [('short',4),('medium',24),('long',208)]:
   docs=[]
   for i in range(40):
    row=[word(alphabet) for _ in range(count)]
    if i%5==1:row[0]=r.choice(rules)
    if i%5==2:row[-1]=r.choice(rules)
    if i%5==3:row[r.randrange(count)]=r.choice(rules)
    if i%5==4:row[::3]=r.choices(rules,k=len(row[::3]))
    docs.append(' '.join(row))
   emit(f'{script}-{size}-{kind}',rules,docs)
(root/'index.tsv').write_text(''.join('\t'.join(row)+'\n' for row in cases))
apis=['is_match','find_any','find','find_all_into','match_ids_into']
def plan(name,rows):
 cells=[f'external/{row[0]}/{api}' for row in rows for api in apis]
 r.shuffle(cells)
 Path(name+'.txt').write_text(''.join(c+'\n' for c in cells))
plan('scripts',cases)
n=len(cases)
for shape in ['front','middle','both','steady','sparse','dense','rewind']:
 alphabet='abcdefghi'
 rules=[(word(alphabet)+'z' if shape=='rewind' else 'z'+word(alphabet)) for i in range(48)]
 docs=[]
 for i in range(40):
  # The repeated z probes are decoys. Surround them with nonmatching text.
  b=list(''.join(r.choices('klmnopq',k=4080+i)))
  if shape in ('front','both'):b[:128]='z_'*64
  if shape in ('middle','both'):b[2048:2144]='z_'*48
  if shape=='steady': b[::12]='z'*len(b[::12])
  if shape in ('dense','rewind'):b[::2]='z'*len(b[::2])
  docs.append(''.join(b)+(r.choice(rules) if i%2 else ''))
 emit(f'probe-48-{shape}',rules,docs)
(root/'index.tsv').write_text(''.join('\t'.join(row)+'\n' for row in cases))
plan('probes',cases[n:])
