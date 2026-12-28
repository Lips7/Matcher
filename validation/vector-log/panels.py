from pathlib import Path
v=Path(__file__).parent
def write(n,l):(v/(n+'.txt')).write_text('\n'.join(dict.fromkeys(l))+'\n')
def read(n):return (v/(n+'.txt')).read_text().splitlines()
def both(l):
 return [c.replace('is_match',a) for c in l for a in ('is_match','find_any')]
write("check",both([x for x in read('quick') if ('early' in x or 'dense' in x or 'mostly' in x or 'scatter' in x or 'varied' in x or '/en-' in x)]))
write("priority",both([x for x in read('quick') if ('499-early' in x or '499-dense' in x or '499-mostly' in x or 'varied' in x or '/en-' in x)]))
write('extra',both([f'filter-held/{kind}-{size}-{length}-{mode}-{rows}/batch_is_match' for kind in ['random','mixed','english'] for size in [8,32,128] for length,mode,rows in [(192,'natural',8),(580,'scatter',8),(796,'mostly',8),(437,'early',16),(448,'dense',8),(382,'near',8),(909,'bursts',16),(487,'prelude',24)]]))
write('std',both([x for x in (v.parent/'witness-log'/'fast.cells').read_text().splitlines()]))
