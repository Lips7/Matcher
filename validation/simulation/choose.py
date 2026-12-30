from pathlib import Path
from hashlib import sha256
import csv
for source in ['novel','unseen','reserve']:
    data='reserve' if source=='reserve' else 'scope'
    records=list(csv.reader(Path('../'+data+'/prepared/cross.tsv').open(),delimiter='\t'))
    for i,width in enumerate(['short','medium','long']):
        rows=[r for r in records if r[0]==source and r[3]==width]
        scales=sorted({int(r[6]) for r in rows})
        for j,op in enumerate(['find_all_into','match_ids_into','find_all_into']):
            kind='mixed' if j<2 else 'normalize'
            size=scales[(j+i)%len(scales)]
            use=min((r for r in rows if int(r[6])==size),key=lambda r:sha256(('25-scan-'+r[1]).encode()).digest())
            print('hold' if source=='reserve' else 'scope',use[1]+'-'+kind,op,use[5],sep='\t')
