from suffix_census import *
for name,lang,band,tag,rules,keys,source,unstable,docs in plan():
    if name not in ('novel','language','natural') or band!='medium' or keys[len(keys)//2][0].isascii():continue
    alphabet=len(set(''.join(keys)))
    cols=alphabet+1
    rows=len({k[:i] for k in keys for i in range(len(k))})
    print(lang,tag,len(keys),int(unstable),rows,cols, round(4*rows*cols/1024), round(4*rows*cols/len(keys)))
