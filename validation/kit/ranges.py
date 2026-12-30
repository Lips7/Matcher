"""Probe the missing document lengths and location of match evidence."""
from pathlib import Path
import sys,shutil,random
out=Path(sys.argv[1])
data=out/'ranges/data/external'
data.mkdir(exist_ok=True,parents=True)
index=[];plans={}
for src in map(Path,sys.argv[2:]):
    for line in (src/'external/index.tsv').read_text().splitlines():
        key,kind,docs,n=line.split()
        lang,size,rule=key.split('-',2)
        if kind!='mixed' or size!='long' or rule not in ('head128','tail128','head2048','tail2048','case24','case512','topics','choices'):continue
        original=(src/'external'/(key+'.docs')).read_bytes().splitlines()
        assert len(original)==int(docs)
        for length in (320,640,1280,2560,4096):
            texts=[]
            for j,doc in enumerate(original):
                # Distribute the start of each slice over the entire document.
                start=random.Random(f'{lang}-{length}-{j}').randrange(max(1,len(doc)-length+1))
                texts.append(doc[start:start+length].decode('utf-8','ignore'))
            case=f'{lang}-{length}-{rule}'
            shutil.copyfile(src/'external'/(key+'.rules'),data/(case+'.rules'))
            (data/(case+'.docs')).write_text('\n'.join(texts)+'\n')
            index.append(f'{case}\t{kind}\t{docs}\t{n}')
            plans.setdefault('ranges',[]).append(f'external/{case}/find')
assert len(index)==len(set(index))
(data/'index.tsv').write_text('\n'.join(index)+'\n')
for name,cells in plans.items():
    random.Random(75891).shuffle(cells)
    (out/'plans'/(name+'.txt')).write_text('\n'.join(cells)+'\n')
    print(name,len(cells))
