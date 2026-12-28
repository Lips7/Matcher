from pathlib import Path
import statistics as st
L=Path(__file__).resolve().parent
for run in ('7random','7wide','7'):
 cells={}
 for row in (L/(run+'.log')).read_text().splitlines()[1:]:
  case,delta,mad,blocks,wall,wblocks,*unused=row.split('\t')
  suite,name,api=case.split('/')
  keys=[suite]
  if run=='7random':
   mode,size,width=name.split('-')
   widths='short' if int(width)<=32 else 'wide'
   keys+=[f'{widths}/{size}/{mode}',f'{size}/{mode}',f'width-{width}']
  elif run=='7wide':
   keys+=[f'width-{name.split("-")[-1]}']
  else:
   if name.startswith('ascii-'): keys.append(name.rsplit('-',1)[0])
   if name.startswith(('en-long-literal','zh-short-literal')): keys.append(suite+'/'+name)
  for key in keys: cells.setdefault(key,[]).append((float(delta.strip('%'))/100+1,1/(float(wall.strip('%'))/100+1)))
 print('group\tcells\tCPU\twall-cost\tmin CPU\tmax CPU')
 for k,values in sorted(cells.items()):
  cpu,wall=zip(*values)
  print(run+'/'+k,len(cpu),*(f'{100*(x-1):+.1f}%' for x in (st.geometric_mean(cpu),st.geometric_mean(wall),min(cpu),max(cpu))),sep='\t')
