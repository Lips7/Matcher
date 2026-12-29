import csv,gzip
from collections import defaultdict
from pathlib import Path
from statistics import mean
here=Path(__file__).resolve().parent
def read(v):
    data=defaultdict(list)
    with gzip.open(here/'results'/f'{v}.tsv.gz','rt') as f:
        for r in csv.DictReader(f,delimiter='\t'):
            key='external/'+r.pop('case')+'/'+r.pop('api')
            data[key].append({k:v if k in ('index','sig') else int(v) for k,v in r.items()})
    return dict(data)
def summarize(data):
    compact={}
    for key,docs in data.items():
        a=docs[0];d={}
        for k in ('index','stride','nrows','table_bytes','reports','full_table'):
            d[k]=a[k];assert all(r[k]==a[k] for r in docs)
        d['docs']=len(docs)
        for k in ('walk','full','lanes','byte_dfa'):
            d[k]=sum(r[k]>0 for r in docs)
        for k in ('size','chars','results','steps','bytes','zero','root','accept','hits','fail','loads','rows','offsets','lines','pages','unique_reports','lru_miss','zero_miss'):
            d[k]=mean(r[k] for r in docs)
        for k in ('rows','offsets','lines','pages'): d['total_'+k]=a['total_'+k]
        for n,m in [('accept','steps'),('zero','steps'),('root','steps'),('accept','bytes'),('fail','steps'),('lru_miss','steps'),('lru_miss','loads'),('zero_miss','lru_miss')]:
            d[n+'_per_'+m]=d[n]/d[m] if d[m] else 0
        compact[key]=d
    return compact
def main():
    for path in sorted((here/'results').glob('*.tsv.gz')):
        v=path.name.split('.')[0];data=read(v)
        ref=read('perturb') if v.startswith('perturb') else read('dense')
        assert data.keys()==ref.keys()
        changed=0
        for key in ref:
            for a,b in zip(ref[key],data[key],strict=True):
                for k in ['doc','size','chars','results']:assert a[k]==b[k],(v,key,k,a[k],b[k])
                if a['sig']!=b['sig']:
                    changed+=1
                if not v.endswith('-nf'):
                    for k in ['walk','full','steps','bytes','accept','hits','zero']:assert a[k]==b[k],(key,k,v)
        print(v,'checked',len(data),'keys',sum(map(len,data.values())),'calls',changed,'changed signatures')
        assert changed==0,(v,changed)
        agg=summarize(data)
        with (here/'results'/f'{v}.txt').open('w') as f:
            out=csv.writer(f,delimiter='\t',lineterminator='\n')
            out.writerow(['cell']+list(next(iter(agg.values()))))
            for key,d in sorted(agg.items()):out.writerow([key]+[round(i,5) if type(i)==float else i for i in d.values()])
if __name__=='__main__':main()
