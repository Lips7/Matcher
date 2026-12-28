from pathlib import Path
import statistics,sys
e=Path(__file__).resolve().parent
def load(tag):
    data={}
    for row in (e/f'{tag}-trace.log').read_text().splitlines():
        parts=row.split()
        if row.startswith('BEGIN '):
            _,fixture,num,n=parts
            key=(fixture,int(num)); size=int(n); visits=[]
        if row.startswith('TRACE '):
            _,inp,view,owned,seen,last,stop,partial,folded=parts
            visits.append([int(inp),int(view),int(owned=='true'),int(seen),int(last),int(stop=='true'),int(partial=='true'),int(folded=='true')])
        if row.startswith('END '):
            data[key]=size,parts[1]=='true',visits
    return data
def agg(label,data):
    count=len(data); calls=[r for _,_,rs in data for r in rs]
    assert all(rs for _,_,rs in data)
    size=sum(n for n,_,_ in data);inp=sum(r[0] for r in calls)
    success=sum(p for _,p,_ in data);early=sum(p and rs[-1][6] for _,p,rs in data)
    projected=sum(r[0] for r in calls if r[2])
    observed=sum(r[3] for r in calls)
    ireturn=sum(r[5] for r in calls)
    reached=sum(r[4] if r[5] else r[1] for r in calls)
    print(label,count,success,early,ireturn,len(calls),size,inp,projected,observed,reached,sep='\t')
print('set','docs','hits','prefix_hits','breaks','windows','input_bytes','considered_bytes','owned_input_bytes','callbacks','searched_bytes',sep='\t')
for ix,tag in enumerate(sys.argv[1:]):
    data=load(tag)
    if ix==0:ref=data
    assert {(k,n,p) for k,(n,p,_) in ref.items()}=={(k,n,p) for k,(n,p,_) in data.items()}
    for shape in ['short','medium','long']:
        for cat in ['topics','choices','exceptions','localized','mixed']:
            agg(f'{tag}-{shape}-{cat}',[v for (k,_),v in data.items() if f'-{shape}-{cat}' in k])
    for example in ('de-long-choices','de-long-localized','fr-long-choices','de-long-topics'):
        agg(tag+'-'+example,[v for (k,_),v in data.items() if k==example])
