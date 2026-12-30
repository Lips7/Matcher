"""Read paired measurement tables only. Usage: python3 -B diagnose.py [ongoing] [Matcher]."""
import csv, sys, hashlib, statistics as st, math, re
from pathlib import Path
here=Path(__file__).resolve().parent
top=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else here.parents[1]
repo=Path(sys.argv[2]).resolve() if len(sys.argv)>2 else top.parents[1]/'Matcher'
sys.path.insert(0,str(repo/'scripts/perf'))
import native_report as n

folders='zero first second third fourth fifth sixth seventh eighth ninth tenth eleventh twelfth thirteenth fourteenth fifteenth sixteenth'.split()
def folder(i):
    base=top/folders[i] if i>1 else top
    archive=base/'package/validation'
    if i<=12 or not (base/'translation' if i==13 else base/'witnesses').exists():return archive
    return base
digests={}
def track(f):
    fn=('./'+str(f.relative_to(here))) if f.is_relative_to(here) else ('ongoing/'+str(f.relative_to(top)) if f.is_relative_to(top) else 'Matcher/'+str(f.relative_to(repo)))
    if fn not in digests:digests[fn]=hashlib.sha256(f.read_bytes()).hexdigest()
    return f
track(Path(n.__file__))
def csvdata(path):
    with track(path).open() as f:
        yield from csv.DictReader(f,delimiter='\t')
def emit(name,*seq):
    with (here/name).open('w') as f:
        for row in seq:print(*row,file=f,sep='\t')
cost={r['cell']:r for r in csvdata(folder(12)/'costs/weights.tsv')}
known={r['name']:r for r in csvdata(folder(11)/'analysis/stream-review/routes.tsv')}
lengths={r['name']:r for r in csvdata(here/'lengths.tsv')}
allpanel='novel-s novel-hold-s novel-b novel-hold-b'
spec=[
 ('c01',1,'main','release'),('i02',2,'main','reports','novel-hold-s'),
 ('i03',3,'main','polish','novel-hold-s'),('c03',3,'cumulative','polish'),
 ('i04',4,'main','blocks','blend-is_match large-bool'),('i05',5,'main','bounded','blend-is_match large-bool'),
 ('c05',6,'cumulative','bounded'),('i06',6,'main','stack6'),('i08',8,'main','proof8'),
 ('c08',8,'cumulative','proof8'),('i09',9,'integration','joint9'),
 ('i10',10,'broad','ends10'),('c10',10,'cumulative','ends10'),
 ('i11',11,'probe','views11'),('r11',11,'reverse','ends10','novel-hold-s novel-hold-b'),
 ('i12',12,'contracts','source12'),('r12',12,'reverse','views11'),('c12',12,'cumulative','source12'),
 ('p01',1,'main','proofs'),('q01',1,'main','combined'),('p06',6,'main','guard6'),
 ('p08',8,'pilot','edges8'),('b09',9,'trial','blend9'),('t09',9,'trial','retire9'),
 ('x12',12,'shifted','extended12'),('s12',12,'contracts','segments12'),
 ('u13',13,'translation','full13'),('h13',13,'impacts','impact13'),('u13r',13,'recheck','reuse13'),
 ('cert14',14,'witnesses','cert14'),('d14',14,'witnesses','direct14')]
rx=re.compile('^external/([a-z]+)-(short|medium|long)-case(24|128|512)/(batch_)?is_match$')
table={}
api=[]
workers=[['label','round','series','panel','sample','worker0','worker1','cpu','targetMs','blocks','pairs','reversed']]
comparisons={'c05','p06','i06','c08','c10','i12','c12'}

def pct(x):
    return f'{x*100:.3f}'
def load(label,i,series,actor,panels=allpanel):
    p=folder(i)/series/'runs'
    reverse=label in {'r11','r12'}
    labels=[row.split() for row in track(p.parent/'results/labels').read_text().splitlines()]
    for panel in panels.split():
        (cores,_,_,base,candidate,ms,blocks,paircount), = [row for row in labels if row[1:3]==[panel,actor]]
        (same,_,_,a1,a2,*aa_plan), = [row for row in labels if row[1:3]==[panel,'aa']]
        assert a1==a2==base and aa_plan==[ms,blocks,paircount] and cores==same
        workers.append([label,i,series,panel,actor,base,candidate,cores,ms,blocks,paircount,int(reverse)])
        plan={}
        sample=track(p/(panel+'-'+actor+'.tsv'))
        aa=n.read(track(p/(panel+'-aa.tsv')),plan=plan)
        noise=n.drift(aa)
        clocks={}
        data=n.read(sample,plan=plan,baselines=clocks)
        for cell,_,(_,units,proof) in plan['schedule'][1]:
            if rx.match(cell) or label in comparisons:
                assert (units,proof)==(cost[cell]['units'],cost[cell]['proof']),cell
        if label in comparisons:
            for key,pairs in data.items():
                name,method=key.split('/')[1:]
                r=known[name]
                if r['folded']=='1' and r['remap']=='1' and name in lengths:
                    c,w=map(st.median,zip(*pairs))
                    api.append(dict(label=label,method=method,width=name.split('-')[1],lang=name.split('-')[0],
                        fixedns=float(cost[key]['ns']),cpuLog=c,wallLog=w,CPUflag=int(all(a>noise[0] for a,b in pairs))-int(all(a< -noise[0] for a,b in pairs)),both=n.direction(pairs,noise)))
        for key,pairs in data.items():
            m=rx.match(key)
            if not m:continue
            lang,width,sz,batch=m.groups()
            p2=[(-a,-b) for a,b in pairs] if reverse else pairs
            assert len(p2)==int(paircount)
            c,w=map(st.median,zip(*p2))
            ac,aw=map(st.median,zip(*aa[key]))
            cpuinc=int(all(a>noise[0] for a,b in p2))-int(all(a< -noise[0] for a,b in p2))
            units,(ns,wall)=clocks[key]
            r=known[key.split('/')[1]]
            mode='B' if batch else 'S'
            route='FR' if r['folded']=='1' and r['remap']=='1' else 'F' if r['folded']=='1' else 'X'
            source=lengths[key.split('/')[1]]
            assert int(r['docs'])==units==int(cost[key]['units'])==int(source['n'])
            assert (label,key) not in table
            table[label,key]=dict(label=label,panel=panel,key=key,mode=mode,lang=lang,width=width,sz=sz,
                route=route,units=units,meanSourceBytes=round(int(source['sum'])/units,2),pairs=len(pairs),
                side0ns=round(ns/units,2),fixedns=float(cost[key]['ns']),cpuLog=c,wallLog=w,CPU=pct(math.expm1(c)),Wall=pct(math.expm1(w)),
                aaCPU=pct(math.expm1(ac)),aaWall=pct(math.expm1(aw)),noiseCPU=pct(math.expm1(noise[0])),noiseWall=pct(math.expm1(noise[1])),
                CPUflag=cpuinc,both=n.direction(p2,noise),pairsCPU=','.join(pct(math.expm1(a)) for a,b in p2))
    print(label,len([1 for a,k in table if a==label]),flush=True)
for params in spec:load(*params)
fields=list(next(iter(table.values())))
emit('cells.tsv',fields,*[[r[f] for f in fields] for r in table.values()])
def rollup(rows):
    def mean(k):
        return pct(math.expm1(st.mean(r[k] for r in rows)))
    def delta(k):
        return pct(sum(r[k]*math.expm1(r['cpuLog']) for r in rows)/sum(r[k] for r in rows))
    def omit(lang):
        return math.expm1(st.mean(r['cpuLog'] for r in rows if r['lang']!=lang))
    langs={r['lang'] for r in rows}
    lo=[omit(l) for l in langs] if len(langs)>1 else [0]
    return [len(rows),mean('cpuLog'),mean('wallLog'),delta('fixedns'),sum(r['cpuLog']>0 for r in rows),sum(r['CPUflag']==1 for r in rows),sum(r['both']==1 for r in rows),sum(r['CPUflag']==-1 for r in rows),sum(r['both']==-1 for r in rows),pct(min(lo)),pct(max(lo))]
stats=[['label','mode','width','kind','n','CPU','wall','fixedUnit','cpuPositive','cpuUp','bothUp','cpuDown','bothDown','omitMin','omitMax']]
for label,*_ in spec:
    for mode in 'SB':
        for width in ['short','medium','long']:
            rows=[r for (a,k),r in table.items() if a==label and r['mode']==mode and r['width']==width]
            for kind in ['all','24','128','512','FR','F','X','FR128','FR512','X24','X128','X512']:
                sel=[r for r in rows if kind in {'all',r['sz'],r['route'],r['route']+r['sz']}]
                if sel:stats.append([label,mode,width,kind,*rollup(sel)])
emit('groups.tsv',*stats)
for mode in 'SB':
    rows=[['name','route',*[s[0] for s in spec]]]
    for a,k in sorted(table):
        r=table[a,k]
        if a=='c12' and r['mode']==mode:
            rows.append([k.split('/')[1],r['route'],*[table.get((s[0],k),{}).get('CPU','') for s in spec]])
    emit('timeline-'+mode+'.tsv',*rows)
emit('workers.tsv',*workers)
emit('inputs.tsv',['path','sha256'],*sorted(digests.items()))

methods=[['label','method','width',*stats[0][4:],'fixedShareOfMethod','fixedShareOfAllFour','fixedDeltaVsMethod','fixedDeltaVsAllFour']]
for label in sorted(comparisons):
    for method in sorted({r['method'] for r in api}):
        batch=method.startswith('batch_')
        allfour=sum(float(v['ns']) for k,v in cost.items() if k.split('/')[-1].startswith('batch_')==batch)
        total=sum(float(v['ns']) for k,v in cost.items() if k.split('/')[-1]==method)
        for width in ['short','medium','long']:
            rows=[r for r in api if (r['label'],r['method'],r['width'])==(label,method,width)]
            assert len(rows)==18,(label,method,width,len(rows))
            w=sum(r['fixedns'] for r in rows)
            d=sum(r['fixedns']*math.expm1(r['cpuLog']) for r in rows)
            methods.append([label,method,width,*rollup(rows),*[f'{100*x:.5f}' for x in [w/total,w/allfour,d/total,d/allfour]]])
emit('contracts.tsv',*methods)
layers=[['mode','width','foldClass','n','observations','minSourceB','maxSourceB','le128','le512','upAt6_8_10_12','flagAtLeastTwo','bothAtLeastTwo','aa6','aa8','aa10','aa12']]
for mode in 'SB':
    for width in ['short','medium','long']:
        for route in ['FR','F','X','all']:
            keys=[k for (label,k),r in table.items() if label=='c12' and r['mode']==mode and r['width']==width and (route=='all' or route==r['route'])]
            docs=[lengths[k.split('/')[1]] for k in keys]
            hist=[ [table[a,k] for a in ('i06','c08','c10','c12')] for k in keys]
            flags=[sum(sum(r[f]>0 for r in row)>=limit for row in hist) for f,limit in [('cpuLog',4),('CPUflag',2),('both',2)]]
            controls=[pct(math.expm1(st.mean(math.log1p(float(row[i]['aaCPU'])/100) for row in hist))) for i in range(4)]
            layers.append([mode,width,route,len(keys),sum(int(r['n']) for r in docs),min(int(r['min']) for r in docs),max(int(r['max']) for r in docs),sum(int(r['le128']) for r in docs),sum(int(r['le512']) for r in docs),*flags,*controls])
emit('consistency.tsv',*layers)
