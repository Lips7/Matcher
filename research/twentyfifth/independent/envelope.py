"""Upper envelopes of *exclusive symbols*, not speed predictions or cycle bounds."""
from graph import *
from statistics import mean
profiles=defaultdict(Counter); times={}
for r in rows(O/'twentysecond/paths/symbols.tsv'):
    _,name,api=r['cell'].split('/')
    c=profiles[name,api]
    f=r['function']
    group=None
    if f=='TOTAL':group='all'
    if f=='<matcher_rs::query::scratch::Ids>::notify':group='notify'
    if '::matching_indices' in f:group='settle'
    if f=='<matcher_rs::query::scratch::Ids>::mask_fact':group='mask'
    if 'Slots<matcher_rs::query::position::' in f:group='slot'
    if api=='find_all_into' and f=='<matcher_rs::compiler::Compiled>::append_find_all' or api=='find' and f.startswith('<matcher_rs::compiler::Compiled>::visit_proofs::<false,'):group='pos'
    if not group:continue
    for key in ['Ir','Bcm','D1mr','calls']:c[group,key]+=float(r[key])
for r in rows(O/'twentysecond/paths/weights.tsv'):
    _,name,api=r['cell'].split('/')
    times[name,api]=float(r['ns'])
assert len(profiles)==56
print('api cells equal_Ir% equal_Bcm% equal_D1mr% weighted_by_ns_Ir%')
scope={'is_match':['notify','settle'],'find':['slot','pos'],'find_all_into':['slot','pos'],'match_ids_into':['notify','settle','mask']}
for a in scope:
    selected=[(k,v) for k,v in profiles.items() if k[1]==a]
    def share(c,ev):return sum(c[g,ev] for g in scope[a])/c['all',ev]
    print(a,len(selected),*(f'{mean(share(c,ev) for k,c in selected):.2%}' for ev in ('Ir','Bcm','D1mr')),f'{sum(times[k]*share(c,"Ir") for k,c in selected)/sum(times[k] for k,c in selected):.2%}')
results={r['name']:Counter({k:int(v) for k,v in r.items() if k not in ['name','family','width']}) for r in rows(BASE/'results.tsv')}
tot=Counter()
print('fixture notify_calls modeled_calls modeled_solo_pair notify_Ir settle_Ir')
for (name,api),c in profiles.items():
    if api!='is_match':continue
    m=results[name]
    frac=(m['single']+m['pair'])/m['calls'] if m['calls'] else 0
    end=m['final_candidates_removed']/m['final_candidates'] if m['final_candidates'] else 0
    est=(frac*c['notify','Ir']+end*c['settle','Ir'])/c['all','Ir']
    tot.update(n=1,est=est,w=times[name,api],cost=times[name,api]*est)
    print(name,f'{c["notify","calls"]:.3f}',f'{m["calls"]/m["docs"]:.3f}',f'{frac:.2%}',f'{c["notify","Ir"]/c["all","Ir"]:.2%}',f'{c["settle","Ir"]/c["all","Ir"]:.2%}')
print('upper scenario using uniform cost per notification and residual candidate',f'{tot["est"]/tot["n"]:.2%}',f'{tot["cost"]/tot["w"]:.2%}',f'{tot["cost"]/sum(times[k] for k in profiles):.2%}')
print('width api cases target fraction among 4 contract costs, all_small_fraction, weighted_solo_pair, weighted_narrow')
for w in ('short','medium'):
    pool={k:v for k,v in times.items() if '-'+w+'-' in k[0] and not k[1].startswith('batch_')}
    assert len(pool)==4*129
    for a in scope:
        part={n:v for (n,api),v in pool.items() if api==a}
        full=sum(part.values())
        small=sum(v*results[n]['small'] for n,v in part.items())/full
        var='calls' if a=='is_match' else 'ready'
        prefix='' if a=='is_match' else 'ready_'
        ab=sum(v*sum(results[n][prefix+x] for x in ['single','pair'])/max(1,results[n][var]) for n,v in part.items())/full
        narrow=sum(v*(results[n][var]-results[n][prefix+'broad'])/max(1,results[n][var]) for n,v in part.items())/full
        print(w,a,len(part),*(f'{t:.2%}' for t in (full/sum(pool.values()),small,ab,narrow)))
