from short_terms import *
from collections import defaultdict
from statistics import median

def run():
    timings=defaultdict(list)
    for p in ('novel-s-guard','novel-hold-s-guard'):
        f=Path(f'../main/runs/{p}.tsv')
        for row in csv.DictReader(f.open(),delimiter='\t'):
            _,case,method=row['cell'].split('/')
            if row['side']=='0' and method!='is_match':timings[case,method].append(int(row['cpu_ns'])/int(row['passes'])/int(row['units_per_pass']))
    print('panel lang size tag width keys docs split would_replay widen_blocks widen_replay later_median later_p95 hits repeats same_end cpu_ns')
    for name,lang,band,tag,rules,keys,source,unstable,docs in plan():
        if name!='novel' or lang in ('ru','el'):continue
        case=f'{lang}-{band}-{tag}'
        cpu=sum(median(ns) for (c,m),ns in timings.items() if c==case)
        words=set(w.encode() for w in keys)
        lengths=sorted(set(map(len,words)))
        w=lengths[-1]; mx=max(128,w*12)
        split=replay=widen=widen_replay=nhits=repeats=same_end=0
        later=[]
        for t in docs:
            data=normal(t).encode()
            n=len(data)
            candidate=(64<=n<384 and w<=n//4)
            split+=candidate; widen+=mx<=n<384
            ends=set();hits=0;visited=set()
            for i in range(1,n+1):
                for l in lengths:
                    if l>i:break
                    token=data[i-l:i]
                    if token in words:
                        ends.add(i)
                        hits+=1
                        visited.add(token)
            nhits+=hits;repeats+=hits-len(visited);same_end+=hits-len(ends)
            if candidate:
                stride=(n-(w-1))//4
                width=n-stride*3
                columns={(end-width-1)%stride for end in ends if end>width}
                later.append(len(columns))
                replay+=len(columns)>8
                widen_replay+=len(columns)>8 and n>=mx
        if not later:later=[0]
        print(name,lang,band,tag,w,len(words),len(docs),split,replay,widen,widen_replay,median(later),sorted(later)[int(.95*len(later))],nhits,repeats,same_end,round(cpu))
if __name__=='__main__':run()
