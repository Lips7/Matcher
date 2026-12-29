"""Build fixed CPU weights using only prior independent A/A trials from the same worker."""
import csv,hashlib,statistics as stats,sys
from pathlib import Path
from collections import defaultdict

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()
panels=('natural-other natural-cjk natural-other-batch natural-cjk-batch '
        'fresh-eval confirm-eval hold-eval rules-eval language-s language-b '
        'novel-s novel-b novel-hold-s novel-hold-b fresh-batch confirm-batch hold-batch rules-batch').split()

def observations(file):
    items=defaultdict(lambda:defaultdict(list))
    proofs={}
    with file.open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            k=row['cell']
            ident=(row['cpu'],row['units_per_pass'],row['proof'])
            assert proofs.setdefault(k,ident)==ident
            cost=int(row['cpu_ns'])/(int(row['units_per_pass'])*int(row['passes']))
            items[k][row['pair'],row['side']].append(cost)
    result={}
    for k,v in sorted(items.items()):
        assert set(v)=={(str(i),str(j)) for i in range(2) for j in range(2)}
        assert {len(x) for x in v.values()}=={8}
        result[k]=(*proofs[k],stats.median(stats.median(w) for w in v.values()))
    return result

def create(folders):
    out=csv.writer(sys.stdout,delimiter='\t',lineterminator='\n')
    out.writerow(['panel','cell','cpu','units','proof','ns','draws','relative_span','control_sha256'])
    binary=None
    count=0
    for p in panels:
        tables={}
        for folder in folders:
            file=folder/'runs'/(p+'-aa.tsv')
            digest=sha(file)
            if digest in tables: continue
            a,b,plan=(line.split()[0] for line in file.with_suffix('.digests').read_text().splitlines())
            binary=binary or a
            assert a==b==binary and sha(folder/'plans'/(p+'.txt'))==plan
            tables[digest]=observations(file)
        assert len(tables)>=2
        first=next(iter(tables.values()))
        assert all(t.keys()==first.keys() for t in tables.values())
        for k in first:
            if p.endswith('-eval') and k.split('/')[-1].startswith('batch_'):continue
            data=[t[k] for t in tables.values()]
            assert len({d[:3] for d in data})==1
            costs=[d[-1] for d in data]
            out.writerow([p,k,*data[0][:3],stats.median(costs),len(costs),max(costs)/min(costs)-1,','.join(tables)])
            count+=1
    assert count==3096
if __name__=='__main__':
    create(list(map(Path,sys.argv[1:])))
