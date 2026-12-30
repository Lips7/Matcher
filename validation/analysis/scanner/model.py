"""Read-only lexical simulation of a factorized suffix table. No native execution."""
from collections import defaultdict, Counter
from pathlib import Path
import csv,sys
here=Path(__file__).resolve().parent
O=here.parents[1]
sys.path.insert(0,str(O/'fifteenth/design'))
import plan
data={r['name']:r for r in csv.DictReader((O/'fifteenth/independent/reach.tsv').open(),delimiter='\t')}
lexical={r["name"]:r for r in csv.DictReader((O/"fifteenth/design/plan.tsv").open(),delimiter="\t")}

def shape(m):
    left=list(dict.fromkeys(k[-4:-2].rjust(2,b'\xff') for k in m.keys if len(k)>=3))
    right=list(dict.fromkeys(k[-2:].rjust(2,b'\xff') for k in m.keys))
    ext={k[i:] for k in m.keys for i in range(1,len(k)-3)}
    c=Counter(sets=1,keys=len(m.keys),short=sum(len(k)<=4 for k in m.keys),left=len(left),right=len(right),
              cells=(len(left)+1)*(len(right)+1),branches=len(ext),extra=262144+2*m.alpha*len(ext),
              dfa=4*m.alpha*len(m.edges),maxwidth=m.maxlen)
    return [b'\xff\xff']+left,[b'\xff\xff']+right,ext,c

def lookup(m,docs,folded,shape):
    left,right,ext,c=shape
    assert max(len(left),len(right))<=256 and c['extra']<=2097152 and c['branches']<32768
    lp={s:i for i,s in enumerate(left)}
    rp={s:i for i,s in enumerate(right)}
    heads={k:i for i,k in reversed(list(enumerate(m.keys)))}
    cells={}
    for i,a in enumerate(left):
        for j,b in enumerate(right):
            key=a+b
            head=next((heads[key[t:]] for t in range(4) if key[t:] in heads),None)
            cells[i,j]=(key in ext,head)
    bins=set()
    tables=set()
    # Reproduce full lexical walk and compare every ordered output including aliases.
    for text in docs:
        d=text.translate(plan.fold).encode()
        src=text.encode() if folded and text.lower()==text.translate(plan.fold) and len(text.encode())==len(d) else d
        src=src if src.lower()==d else d
        src=b'\xff'*3+src
        look=b'\xff'*3+d
        labels=[(0,0)]
        assert not folded or d.lower()==d
        visits=set();rows=set()
        for i in range(2,len(look)+1):
            key=look[i-2:i]
            partial=b'\xff'+key[1:]
            row=lp.get(key,lp.get(partial,0));col=rp.get(key,rp.get(partial,0))
            labels.append((row,col))
            if i>=4:visits.add(int.from_bytes(src[i-2:i],'little')//32)
        c['docs']+=1;c['bytes']+=len(d)
        state=0
        spent=0;stopped=False
        for j,b in enumerate(d):
            while state and b not in m.edges[state]:state=m.fail[state]
            state=m.edges[state].get(b,0)
            end=j+1
            ab=labels[end][0];cd=labels[end+2][1]
            rows.add((ab*256+cd)//32)
            branch,head=cells[ab,cd]
            if branch:
                c['branchEnd']+=1
                w=4
                key=d[end-w:end]
                assert key in ext
                while key in ext:
                    w+=1;spent+=1
                    if w>end:break
                    key=d[end-w:end]
                    head=heads.get(key,head)
                c['branchHit']+=head is not None
                c['longHit']+=head is not None and len(m.keys[head])>4
                if not stopped and spent>64+(end+3)//4 and 4*((end+3)//4)<len(d):
                    c['stopped']+=1;c['remaining']+=len(d)-4*((end+3)//4);stopped=True
            if branch or head is not None:c['nonempty']+=1
            if head is not None:
                c['hits']+=1
                out=[]
                while head!=-1:
                    out.append(head)
                    head=m.table[head][-1]
                c['reports']+=len(out)
                assert m.ends[state]==out
            else:assert not m.ends[state]
        c['extLookups']+=spent
        bins|=visits;tables|=rows
        c['mapLines']+=len(visits);c['cellLines']+=len(rows)
    c['mapBytes']=len(bins)*64;c['tableBytes']=len(tables)*64
    return c

def prefilter_possible(m,folded):
    # Reject a byte prefilter only if no covering set of three bytes exists.
    # A folded ASCII letter needs both cases. Without folding every byte costs 1.
    def budget(keys,n):
        if not keys: return True
        if n<=0: return False
        for b in sorted(set(min(keys,key=len))):
            cost=1+int(folded and 97<=b<=122)
            if cost<=n and budget([k for k in keys if b not in k],n-cost):return True
        return False
    starts=set(k[0] for k in m.keys)
    return sum(1+int(folded and 97<=b<=122) for b in starts)<=3 or (len(m.keys)<=100 and budget(m.keys,3))

def main():
    groups=defaultdict(Counter)
    ignored=Counter()
    print('long-fixture left right cells branches extra dfa mapBytes tableBytes extLookups bytes stopped')
    for fam,name,width,band,docs,g,facts,folded in plan.corpus():
        r=data[name]
        if not int(r['tables']):continue
        keys=[k.encode() for k in g]
        if min(map(len,keys))>=4 or sum(map(len,g.values()))<16:
            if width in ('long','all'):ignored[r['family']]+=1
            continue
        m=plan.Machine(g)
        if prefilter_possible(m,folded):
            if width in ('long','all'):ignored['possible_prefilter:'+r['family']]+=1
            continue
        s=shape(m)
        c=lookup(m,docs,folded,s)
        assert (c['hits'],c['reports'])==(int(lexical[name]['heads_seen']),int(lexical[name]['reports'])),name
        if r['family']=='folded_case':
            labels=['case',band]
            if width=='long':
                print(name,*(c[k] for k in ('left','right','cells','branches','extra','dfa','mapBytes','tableBytes','extLookups','bytes','stopped')))
        else:
            labels=[r['family']]
            if width in ('long','all'):
                print(name,*(c[k] for k in ('left','right','cells','branches','extra','dfa','mapBytes','tableBytes','extLookups','bytes','stopped')))
        for label in labels:groups[label,width].update(c)
    print('Skipped or unmodeled tables',ignored)
    assert groups['case','long']['sets']==27
    fields=('sets keys short cells branches extra dfa docs bytes hits reports nonempty branchEnd branchHit longHit extLookups stopped remaining mapBytes tableBytes').split()
    print('group width',*fields,'head% branch% extras% KiB_Tables/dict Lines/doc')
    for (group,width),c in sorted(groups.items()):
        print(group,width,*(c[k] for k in fields),*(f'{c[k]/c["bytes"]:.2%}' for k in ('hits','branchEnd','extLookups')),
              round((c['mapBytes']+c['tableBytes'])/1024/c['sets'],1),round((c['mapLines']+c['cellLines'])/c['docs'],1))
    allcost=[r for r in data.values() if float(r['cpu'])>0]
    for width in ('short','medium','long','all'):
        rows=[r for r in allcost if width=='all' or r['width']==width]
        a=sum(float(r['cpu']) for r in rows if r['family']=='folded_case')
        b=sum(float(r['cpu']) for r in rows)
        print(width,round(a/b*100,2))
    old=plan.samples()
    for api in ('is_match','find','match_ids_into','find_all_into','all'):
        chosen={(n,a):v for (n,a),v in old.items() if a==api or api=='all'}
        print('historical exposure',api,len(chosen),round(sum(v for (n,a),v in chosen.items() if data[n]['family']=='folded_case')*100/sum(chosen.values()),2))
if __name__=='__main__':main()
