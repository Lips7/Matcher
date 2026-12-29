"""Inspect the original case24 selectors, including counterexamples and batch-only background."""
from replay import E,O,P,n,read,math,med

exposure={r['fixture']:r for r in read(P/'exposure.tsv')}
counts={r['name']:r for r in read(P/'counts.tsv') if r['mode']=='whole' and r['name'] in exposure}
plans={r['name']:r for r in read(O/'fifteenth/design/plan.tsv') if r['name'] in exposure}
assert exposure.keys()==counts.keys()==plans.keys()
data={}
for panel in ('novel-s','novel-hold-s','novel-b','novel-hold-b'):
    for trial in ('aa','mask14','raw14','batch13'):
        root=O/'thirteenth/packets' if trial=='batch13' else E
        data.setdefault(trial,{}).update(n.read(root/'runs'/f'{panel}-{trial}.tsv'))

def pct(x):
    return f'{math.expm1(x)*100:+.2f}'

print('name blocks active/block taps/block heads/100B outputs/100B old_verify new_verify '
      'S_ids S_pos B_ids B_pos S_pos0 S_pos1 S_pos_wall S_pos_aa S_pos_raw14 S_pos_batch13')
for key,r in sorted(exposure.items()):
    counts_row,plan=counts[key],plans[key]
    assert plan['targets']==counts_row['native_targets'] and plan['reports']==counts_row['allhits']
    assert counts_row['bytes']==r['bytes']==plan['bytes']
    rates=(int(r['active'])/int(r['blocks']),int(r['tap'])/int(r['blocks']),
           100*int(plan['heads_seen'])/int(plan['bytes']),100*int(plan['reports'])/int(plan['bytes']))
    keys=['external/'+key+'/'+api for api in ('match_ids_into','find_all_into','batch_match_ids','batch_find_all')]
    pos=keys[1]
    results=[med(data['mask14'][k]) for k in keys]
    results.extend(row[0] for row in data['mask14'][pos])
    results.append(med(data['mask14'][pos],1))
    results.extend(med(data[trial][pos]) for trial in ('aa','raw14','batch13'))
    print(key,r['blocks'],*(f'{x:.2f}' for x in rates),plan['targets'],r['verify'],*map(pct,results))
