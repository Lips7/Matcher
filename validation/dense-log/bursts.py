from pathlib import Path
from random import Random
from sys import argv
r=Random(75454)
cases=[]
root=Path(argv[1])/'external'
root.mkdir(exist_ok=True,parents=True)
apis=['is_match','find_any','find','find_all_into','match_ids_into']
for shape in ['edge','middle','mid-burst','front','steady','dense','rewind','sparse','early','partial']:
 size=48
 alphabet='bcdefghi'
 rules=['a'+''.join(r.choices(alphabet,k=r.randint(4,9))) for _ in range(size-1)] + ['aQ']
 if shape=='rewind':rules=['á'+word[1:] for word in rules]
 docs=[]
 for i in range(36):
  b=list(''.join(r.choices('klmnopq',k=16384+i if shape in ('middle','mid-burst','front') else 4096+i)))
  m=len(b)//2
  if shape in ('front','middle','mid-burst'):b[:80]='a!'*40
  if shape=='middle': b[m+32:m+34]='a!'
  if shape=='mid-burst': b[m:m+96]='a!'*48
  if shape in ('edge','partial'):b[:m]='a!'*(m//2)
  if shape=='partial':b[-256:]='a!'*128
  if shape=='steady': b[::12]='a'*len(b[::12])
  if shape in ('dense','rewind','early'):b[::2]=('á' if shape=='rewind' else 'a')*len(b[::2])
  docs.append((r.choice(rules) if shape=='early' else '')+''.join(b)+(r.choice(rules) if i%2 else ''))
 assert len(set(rules))==len(rules)
 assert len(set(docs))==len(docs)
 name=f'bursts-48-{shape}'
 for ext,content in [('docs',docs),('rules',rules)]:
  (root/f'{name}.{ext}').write_text(''.join(x+'\n' for x in content))
 cases.append((name,'literal',str(len(docs)),str(len(rules))))
(root/'index.tsv').write_text(''.join('\t'.join(row)+'\n' for row in cases))
cells=[f'external/{row[0]}/{api}' for row in cases for api in apis]
r.shuffle(cells)
Path('bursts.txt').write_text(''.join(c+'\n' for c in cells))
