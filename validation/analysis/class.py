from pathlib import Path
from collections import Counter
import csv,sys
top=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(top/'eleventh/structure'))
sys.argv=[sys.argv[0],'--repo',str(top/'twelfth/early/base')]
from structure import roots,opts,parse
paths={**roots,'main-books':'ongoing/eleventh/books/fixed/data','vocab':'ongoing/twelfth/vocabulary/prepared/data','more':'ongoing/fourteenth/more-prose/data'}
with (top/'twelfth/early/coverage.tsv').open() as f:cover={r['name']:r for r in csv.DictReader(f,delimiter='\t')}
stats=Counter()
print('family name direct positive joined eligible proof fallback')
for family,rel in paths.items():
    path=opts.scratch/rel/'external'
    for line in (path/'index.tsv').read_text().splitlines():
        name,kind,*_=line.split('\t')
        if kind!='mixed':continue
        facts,rules,_=parse((path/(name+'.rules')).read_text().splitlines())
        p=[r for r,v in rules if not v]
        single=sum(1 for r in p if len(r)==1 and facts[r[0]][1]==1)
        c=cover.get(name,{})
        print(family,name,single,len(p),len(rules),*[c.get(x,0) for x in ('eligible','proof','fallback')])
        if c and int(c['eligible']) or family in ('main-books','vocab','more'):
            stats[family,bool(single)]+=1
print(stats,file=sys.stderr)
