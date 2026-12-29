"""Re-score saved matched pairs on natural stable groups and control families."""
import sys, csv, math
from pathlib import Path
from statistics import median
from collections import Counter
sys.path.insert(0,'/workspace/Matcher/scripts/perf')
import native_report as n
here=Path(__file__).resolve().parent
panels=['natural-other','natural-cjk','natural-other-batch','natural-cjk-batch',
       'fresh-eval','confirm-eval','hold-eval','rules-eval','language-s','language-b',
       'novel-s','novel-b','novel-hold-s','novel-hold-b']+[p+'-batch' for p in ['fresh','confirm','hold','rules']]
static={r['case'].replace('-medium-','-long-'):r for r in csv.DictReader((here.parents[1]/'diagnosis/notes/final-activation.txt').open(),delimiter=' ')}
def stable(name):
    row=static.get(name,{})
    return row.get('plan')=='stable' and row.get('index')=='leads'
affected={name for name in static if stable(name)}
assert len(affected)==18
print('group mode fixtures cells gCPU unitCPU base-share(%) impact(pp) both- both+ flags- flags+')
for worker in ('full13','weave13'):
 root=here.parent/'translation/runs'
 found={}
 for p in panels:
    plan={}
    aa=n.read(root/f'{p}-aa.tsv',plan=plan)
    noise=n.drift(aa)
    clocks={}
    data=n.read(root/f'{p}-{worker}.tsv',plan=plan,baselines=clocks)
    for k,pairs in data.items():
        _,name,api=k.split('/')
        isb=api.startswith('batch_')
        if isb and p.endswith('-eval'):continue
        function=api.removeprefix('batch_').removesuffix('_into')
        cls=(name,isb,function)
        assert cls not in found
        found[cls]=(k,pairs,clocks[k],n.direction(pairs,noise))
 assert len(found)==3096
 print(worker)
 def summarize(label,fn):
    for isb in (False,True):
        selected=[v for (name,b,a),v in found.items() if b==isb and fn(name,a)]
        if not selected:continue
        total=sum(bs[1][0]/bs[0] for (name,b,a),(_,_,bs,_) in found.items() if b==isb)
        share=sum(bs[1][0]/bs[0] for _,_,bs,_ in selected)/total
        sample={k:pairs for k,pairs,_,_ in selected}
        clocks={k:c for k,_,c,_ in selected}
        f,c,g,*_=n.summarize(sample,(0,0))
        u=sum(bs[1][0]/bs[0]*math.expm1(median(x for x,y in pp)) for _,pp,bs,_ in selected)/(total*share)
        d=Counter(marker for _,_,_,marker in selected)
        print(label,'batch' if isb else 'single',f,c,f'{g:+.2%}',f'{u:+.2%}',f'{share:.2%}',f'{u*share*100:+.3f}',sum(all(x<0 for x,y in pp) for pp in sample.values()),sum(all(x>0 for x,y in pp) for pp in sample.values()),d[-1],d[1])
 def active(name,a):return name in affected and a!='is_match'
 summarize('all',lambda x,a:True)
 summarize('active',active)
 summarize('complete',lambda x,a:active(x,a) and a!='find')
 summarize('noHindi',lambda x,a:active(x,a) and not x.startswith('hi-'))
 summarize('else',lambda x,a:not active(x,a))
 summarize('otherLong',lambda x,a:'-long-' in x and x not in affected and a!='is_match')
 summarize('naturalLongOthers',lambda x,a:x in static and x not in affected and a!='is_match')
 summarize('allMediumStable',lambda x,a:stable(x.replace('-medium-','-long-')) and '-medium-' in x and a!='is_match')
 summarize('allShortStable',lambda x,a:stable(x.replace('-short-','-long-')) and '-short-' in x and a!='is_match')
 summarize('allWitness',lambda x,a:a=='is_match')
 for api in ('is_match','find','match_ids','find_all'):
    summarize('targets/'+api,lambda x,a:x in affected and a==api)
 for lang in ('ar','he','hi','el','ru','ko','zh','ja'):
    summarize(lang+'Long',lambda x,a:x in static and x.startswith(lang+'-') and a!='is_match')
 for part in ('head','tail','head128','head512','head2048','tail128','tail512','tail2048'):
    summarize(part,lambda x,a:active(x,a) and part in x)
 with (here/(worker+'.tsv')).open('w') as out:
    print('name','batch','api','gCPU','base','bothLower','bothHigher','flag',sep='\t',file=out)
    for (name,b,a),(k,pairs,cl,marker) in sorted(found.items()):
        if name in affected:
            print(name,int(b),a,round(100*math.expm1(median(x for x,y in pairs)),3),round(cl[1][0]/cl[0],2),int(all(x<0 for x,y in pairs)),int(all(x>0 for x,y in pairs)),marker,sep='\t',file=out)
