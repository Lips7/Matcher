from pathlib import Path
import sys, math, statistics as st
L=Path(__file__).resolve().parent
for run in sys.argv[1:]:
 out={}
 for line in (L/f'{run}.log').read_text().splitlines()[1:]:
  c,delta,mad,b,*r=line.split('\t')
  cell=c.split('/')[1]
  category=cell.rsplit('-',1)[0] if c.startswith('external/') else c.split('/')[0]
  width=cell.rsplit('-',1)[1]
  keys=[category]
  if not c.startswith('external/'): keys.append(category+'/'+cell)
  elif category.startswith('width'): keys.append('legacy width '+width)
  else: keys.extend([category+'/'+width, 'width '+width, category+' widths '+('8–64' if int(width)<=64 else '65–128')])
  for k in keys: out.setdefault(k,[]).append((float(delta.strip('%'))/100+1,b))
 for k,values in sorted(out.items()):
  cpu=[x[0] for x in values]
  wins=sum(x<1 for x in cpu)
  print(f'{run:<8} {k:<40} {len(cpu):2} {(st.geometric_mean(cpu)-1)*100:+6.1f}% {(min(cpu)-1)*100:+6.1f}% {(max(cpu)-1)*100:+6.1f}% {wins:2} lower CPU cells')
