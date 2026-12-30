from pathlib import Path
import re,sys,hashlib
root=Path(sys.argv[1])
names="seventeenth eighteenth nineteenth twentieth twentyfirst twentysecond twentythird twentyfourth twentyfifth twentysixth".split()
seen=set()
for name in names:
    folder=root/name
    files=sorted(folder.glob("*.patch"))
    files.extend(sorted(folder.glob("*/*.patch")))
    files.extend(sorted(folder.glob("*/*/*.patch")))
    n=0
    for p in files:
        blob=p.read_bytes()
        sha=hashlib.sha256(blob).hexdigest()
        if sha in seen:continue
        seen.add(sha)
        n+=1
        current=''
        for line in blob.decode('utf8',errors='replace').splitlines():
            if line.startswith('+++ '):current=line[4:]
            elif line.startswith('+') and not line.startswith('+++') and (
                    re.search(r'query/literals/first\.rs|views/mapping/stream\.rs|search/first\.rs',current)
                    or re.search(r'first_starts_earliest|\.deeper\b|normalized_first|source_range_from_end|settled_prefix_literal|normalize_prefix|scan_dfa\b',line)):
                print(p.relative_to(root),sha[:12],current,line[:180],sep='\t')
    print(name,len(files),n)
print('unique',len(seen))
