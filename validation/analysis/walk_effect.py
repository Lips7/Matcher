"""Aggregate scalar walk probe counts from archive/matcher-ongoing-01 by input contract."""
import sys,csv,gzip
from collections import defaultdict,Counter
from pathlib import Path
allcases=defaultdict(Counter)
rows=defaultdict(Counter)
dictionaries={}
f=Path(sys.argv[1])
with gzip.open(f,'rt') as t:
    for r in csv.DictReader(t,delimiter='\t'):
        lang,size,dictionary=r['case'].split('-')
        api=r['api'].replace('batch_','')
        key=dictionary,size,('seek' if api in ('is_match','find') else 'all')
        allcases[key]['docs']+=1
        n=rows[key]
        for k in ('walk','steps','bytes','zero','accept','root','rows','lines','pages','hits'):
            n[k]+=int(r[k])
        if int(r['walk']): dictionaries[lang,dictionary]=(r['index'],int(r['table_bytes'])//1024,int(r['stride']))
print('dictionary length api docs scalar steps zero root accepts lines pages')
for key,m in sorted(rows.items()):
    print(*key,allcases[key]['docs'],m['walk'],m['steps'],*[round(m[k]/max(1,m['steps']),3) for k in ('zero','root','accept','lines','pages')])
print('language dictionary index KiB stride')
for k,v in sorted(dictionaries.items()):print(*k,*v)
