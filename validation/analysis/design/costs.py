"""Reweight saved view-side per-unit figures by API; no new timings."""
from plan import HERE,O,samples,Counter,defaultdict,csv
def pct(a,b):return f'{a/b:.2%}' if b else '-'
old=samples()
groups={r['name']:r for r in csv.DictReader((HERE/'plan.tsv').open(),delimiter='\t')}
groups={k:v for k,v in groups.items() if v['family'] not in ('software','vocab','books')}
assert len(groups)==387 and {k for k,a in old}==set(groups)
print('width action cells CPU_ns case_share folded_long_share nonfolded_share')
for width in ('short','medium','long','all'):
    for api in ('is_match','find','match_ids_into','find_all_into','complete','all'):
        part={k:ns for k,ns in old.items() if (width=='all' or groups[k[0]]['width']==width)
              and (api=='all' or api==k[1] or (api=='complete' and k[1] in ('find_all_into','match_ids_into')))}
        assert part
        total=sum(part.values())
        tags=Counter()
        for (name,_),v in part.items():tags[groups[name]['group']]+=v
        print(width,api,len(part),round(total),*(pct(tags[t],total) for t in ('folded_case','folded_long','nonfolded')))
print('group width endpoints/doc reports/doc reports/kB old/new-DFA-meta per1_live duo_live wide_live var_slices_saved_per_doc allocated_maxB')
for tag in ('folded_case','folded_long','nonfolded','software','books','vocab'):
    for width in ('short','medium','long','all'):
        data=[r for r in csv.DictReader((HERE/'plan.tsv').open(),delimiter='\t') if r['group']==tag and r['width']==width]
        if not data:continue
        c=Counter()
        for r in data:c.update({k:int(v) for k,v in r.items() if k not in ('name','family','width','group')})
        print(tag,width,round(c['heads_seen']/c['docs'],2),round(c['reports']/c['docs'],2),round(1000*c['reports']/c['bytes'],2),
              f"{c['old']}/{c['new']}",*(pct(c[k],c['live']) for k in ('live1','live2','live_more')),round(c['live2']/c['docs'],2),max(int(r['budget']) for r in data))
