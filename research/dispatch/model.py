"""Replay the proposed preflight. Check suffix coverage independent of matching speed."""
import hashlib, subprocess, sys
from pathlib import Path
here=Path(__file__).resolve().parent
repo=Path(sys.argv[1]) if len(sys.argv)>1 else Path('/workspace/Matcher')
data=Path(sys.argv[2]) if len(sys.argv)>2 else Path('/workspace/scratch/rethink/mine/compounds/external')
rev=(here/'revision').read_text().strip()
raw=subprocess.check_output(['git','-C',repo,'show',rev+':matcher_rs/process_map/NORMALIZE.txt']).decode()
norm=dict(row.split('\t') for row in raw.splitlines())
assert all(norm.values())
edits={c for c,v in norm.items() if not v.isascii()}
table=bytearray(256)
for c in edits:
    b=c.encode()
    table[b[0]]|=1<<((b[1]&63)>>3)
print('table SHA256',hashlib.sha256(table).hexdigest())
def probe(text,N):
    b=text.encode()
    start=0
    if N and len(b)>=128:
        while start+N<len(b):
            possible=[i for i in range(start,start+N) if table[b[i]] & 1 << ((b[i+1]&63)>>3)]
            if len(possible)>N//8:break
            found=next((i for i in possible if next(iter(b[i:i+4].decode(errors='ignore'))) in edits),None)
            if found is not None:
                start=found
                break
            start+=N
        while start<len(b) and b[start]&192==128:start+=1
    assert edits.isdisjoint(b[:start].decode())
    remain=b[start:]
    if len(remain)<=64 and edits.isdisjoint(remain.decode()):remain=b''
    assert not (edits.intersection(text) and not remain)
    return len(remain)==0
cases=0
for size in [0,16,32,64]:
    for offset in [0,15,16,17,31,32,33,63,64,65,126,127,128,255]:
        for pad in [0,63,64,65,129]:
            for key in ['ß','Ａ','क','㍿','𝛂','𝛄','🙂']:
                assert probe(' '*offset+key+' '*pad,size) <= (key not in edits)
                cases+=1
print('checked UTF-8 boundary combinations',cases)
print('width cohort docs raw unresolved')
for lang in ['ar','he','hi']:
    docs=(data/f'{lang}-long-head128.docs').read_text().splitlines()
    assert all(len(d.encode())>=4096 for d in docs)
    for freq in ['head','tail']:
        for count in [128,512,2048]:
            assert docs==(data/f'{lang}-long-{freq}{count}.docs').read_text().splitlines()
    for size in [0,16,32,64]:
        clear=sum(probe(text,size) for text in docs)
        print(size,lang,len(docs),clear,len(docs)-clear)
