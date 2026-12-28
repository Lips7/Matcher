from collections import Counter,defaultdict
from pathlib import Path
import sys
counts=defaultdict(Counter)
for line in Path(sys.argv[1]).read_text().splitlines():
    suite,name,size,checked,*extra=line.split('\t')
    for key in [suite]+(['total'] if suite!='diagnostic' else []):
        c=counts[key]
        c['fixtures']+=1
        c['rules']+=int(size)
        c['screened']+=checked=='check'
        if extra:
            action,maxfan,posts,distinct,length = extra
            c[action]+=1
            c['maxfan']=max(c['maxfan'],int(maxfan))
            c['postings']+=int(posts)
            c['saved-distinct']+=int(distinct) if action=='discard' else 0
            c['saved-bytes']+=int(length) if action=='discard' else 0
keys=['fixtures','rules','screened','keep','discard','maxfan','postings','saved-distinct','saved-bytes']
print('suite',*keys,sep='\t')
for suite in sorted(counts):
    print(suite,*(counts[suite][key] for key in keys),sep='\t')
