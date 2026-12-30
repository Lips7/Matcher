"""Validate shared report links, source aliases and row counts for evidence15.
No search-engine calls or timing. Exact vector size model assumes x86_64 Evidence=16."""
from plan import *
def check(m):
    count=len(m.entries)
    assert all(0<len(k)<=65535 for k in m.keys)
    places=[None]*count
    for idx,first in enumerate(m.heads):
        places[first]=idx
    extras=[]
    for pattern,slot in enumerate(places):
        if slot is None:
            places[pattern]=len(m.heads)+len(extras)
            extras.append(pattern)
    table=[]
    for pos in m.heads+extras:
        k,w,target=m.entries[pos]
        after=m.table[pos][-1]
        table.append((pos,len(k),places[after] if after!=-1 else -1, target if len(target)<=2 else []))
    assert len(table)==len(m.heads)+count-len(set(m.heads))
    assert len(table)<=(2<<20)//40 and len(table)<=65535
    for u,head in m.headidx.items():
        seen=[]
        at=head
        while at!=-1:
            pat,width,at,inside=table[at]
            key,_,original=m.entries[pat]
            assert width==len(key)
            assert (inside if inside else original)==original
            seen.append(pat)
            assert len(seen)<=count
        assert seen==m.ends[u]
    return len(table)

def totals():
    values={r['name']:r for r in csv.DictReader((HERE/'plan.tsv').open(),delimiter='\t')}
    old=samples()
    by=defaultdict(Counter)
    for family,name,width,band,docs,groups,facts,folded in corpus():
        if width not in ('medium','all'):continue
        v=values[name]
        tag=v['group']
        m=Machine(groups)
        n=check(m)
        assert n==sum(int(v[k]) for k in ('heads','spellings'))-int(v['distinct_heads'])
        bytes40=n*40
        assert len(m.heads)==int(v['heads'])
        if tag=='folded_case':
            assert not m.quads
            assert min(map(len,m.keys))<4
            assert (1<<((m.alpha-1).bit_length()))*len(m.edges)*4<=10<<20
        if tag=='folded_long':assert m.quads and not m.counted
        tags=[tag]
        if tag=='folded_case':tags.append(band)
        if tag=='folded_long':tags.append('long:always_quads' if len(m.keys)<=128 else 'long:long_dfa')
        for group in tags:
            c=by[group]
            c.update(sets=1,heads=len(m.heads),extra=n-len(m.heads),slots=n,cost=bytes40,entries=len(m.entries),edges=len(m.edges)*m.alpha*4)
            c['max']=max(c['max'],bytes40)
    print('group sets heads extras shared_rows added_bytes max_bytes extra_over_edge_bytes')
    for tag,c in sorted(by.items()):
        print(tag,c['sets'],c['heads'],c['extra'],c['slots'],c['cost'],c['max'],f"{c['cost']/c['edges']:.2%}")
    print('Folded subsets. Skip all Quads admissions. One historical unit per cell.')
    for width in ['short','medium','long']:
        chosen={k:v for k,v in old.items() if values[k[0]]['width']==width and k[1] in ('match_ids_into','find_all_into')}
        assert len(chosen)==258
        total=sum(chosen.values())
        for chosen_tag in ('folded_case','folded_long'):
            active={k:v for k,v in chosen.items() if values[k[0]]['group']==chosen_tag and values[k[0]]['quads']=='0'}
            c=Counter()
            for name in {name for name,a in active}:
                c.update({k:int(v) for k,v in values[name].items() if k not in ('group','width','family','name')})
            print(width,chosen_tag,len(active),f'{sum(active.values())/total:.2%}',*[c[k] for k in ('docs','reports','old','new','full_chain','sparse','dense','retired','live','live_more')])
if __name__=='__main__':totals()
