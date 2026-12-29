from pathlib import Path
import sys,csv,math,statistics,re
from collections import Counter,defaultdict
sys.path.insert(0,'src/iso/scripts/perf')
import native_report as n
base=Path('runs')
def read_counters(v='iso',size='medium'):
    with (base/f'count-{v}.tsv').open() as f:
        for r in csv.DictReader(f,delimiter='\t'):
            if size and '-'+size+'-' not in r['case']:continue
            data=Counter()
            for token in (r["counts"]+','+r["flags"].replace("alias=","eligible=").replace("quads=","qplan=")).split(','):
                if not token:continue
                k,x=token.split('=');data[k]=int(x)
            for k in ('row','bytes','chars','results','maxlen','keys','changed'):data[k]=int(r[k])
            data.update(docs=1,matched=int(data['results']>0),shortbuf=int(data['bytes']<384))
            yield r,data
def summarize(v='iso',size='medium',api='find_all_into',keys=None):
    if not keys:keys='docs shortbuf changed matched results joined reject separate fold alias retry project prefix preject pcheck pverify pcmp buffer lanes6 lanes4 replay dfa scalar zero hit aliashit retired saturated duplicate maxed'.split()
    groups=defaultdict(Counter)
    for r,d in read_counters(v,size):
        if api and r['api']!=api:continue
        groups[(r['case'],r['plan'],r['detail'],d['maxlen'])].update(d)
    print('case plan index maxlen',*keys)
    for k,d in sorted(groups.items()):print(*k,*[d[x] for x in keys])
def load(name,comp):
    layout={}
    samples={}
    for var in comp.split(','):
        baseline={}
        rows=n.read(base/f'{name}-{var}.tsv',plan=layout,baselines=baseline)
        samples[var]=(rows,baseline)
    return samples
def compare(name='medium',comp='aa,current,predecessor,delta',groupby='case'):
    data=load(name,comp)
    controls=next(iter(data.values()))[0]
    drift=n.drift(controls)
    def key(c):
        _,case,api=c.split('/')
        lang,sz,tag=case.split('-',2)
        return dict(case=case,language=lang,api=api,full=case+'_'+('witness' if api=='is_match' else 'complete'),tag=tag,size=sz,panel='total',cell=case+'/'+api)[groupby]
    prefix=sorted(set(map(key,controls)))
    print('group n',*data,'low high')
    for k in prefix:
        out=[]
        for mode,(rows,bs) in data.items():
            subset={c:x for c,x in rows.items() if key(c)==k}
            f,nc,cpu,wall,lo,hi=n.summarize(subset,drift)
            out.append('%+.2f'%(cpu*100))
            if mode==comp.split(',')[1]:flags=(lo,hi)
        print(k,nc,*out,*flags)
    print('AA_p90',*[round(100*math.expm1(x),2) for x in drift])
    for k,(rows,bs) in data.items():
        f,nc,cpu,wall,lo,hi=n.summarize(rows,drift)
        cost=n.cost_mix(rows,bs,replay=False)[0]
        print(k,f,nc,*['%+.2f'%(x*100)for x in (cpu,wall,cost)],lo,hi)
if __name__=='__main__':
    if sys.argv[1]=='timing':compare(*sys.argv[2:])
    if sys.argv[1]=='activation':summarize(*sys.argv[2:])
