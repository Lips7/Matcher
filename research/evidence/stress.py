"""A small set of logical execution counterexamples, without timing."""
from pathlib import Path
import sys
folder=Path(sys.argv[1]);folder.mkdir(exist_ok=True)
pairs=['A','beyond','Alpha','cat','Beta','dog','Gamma','tail','Delta','warm','Zed','word']
expanded=['fi','beyond','FF','cat','ffi','dog','F','tail','Delta','warm','Zed','word']
near=['a'*31+'b','beyond','Alpha','cat','Beta','dog','Gamma','tail','Delta','warm','Zed','word']
skip=['漢語','言葉','歴史','地球','音節','資料','海面','運行','世界','文化','始点','判定']
cases=[
    ('raw-rejected',pairs,'a'*4096),
    ('raw-late',pairs,'a'*4096+'A'),
    ('raw-empty',pairs,'='*4096),
    ('source-expand',expanded,'ﬃ'*1365+'-'),
    ('source-order',expanded,'ﬃ'*1365+'F'),
    ('early-a',pairs,'A'+'a'*4096),
    ('prefix-active',near,'a'*4096),
    ('prefix-late',near,'a'*4096+'b'),
    ('prefix-cut',near,'a'*4096+'b'+'.'*16384),
    ('nonascii-empty',skip,'a'*4096),
]
with (folder/'index.tsv').open('w') as f:
    for label,words,text in cases:
        for mode in ('mixed','normalize'):
            name=label+'-'+mode
            print(name,mode,1,len(words),sep='\t',file=f)
            (folder/(name+'.rules')).write_text('\n'.join(words)+'\n')
            (folder/(name+'.docs')).write_text(text+'\n')
