exec(open('gates.py').read().split("print('family")[0])
for case in open('notes/mixture-census.txt'):
 c=case.split()
 if len(c)!=9 or c[0]=='case':continue
 case=c[0];rows=Path('mixture/external/'+case+'.rules').read_text().splitlines()
 words=sorted(set(w for r in rows for w in terms(r)))
 estimates=gate(words)
 if estimates and int(c[2]):
  print(case,c[-2],c[-1],*estimates[2:6],*estimates[-4:])
