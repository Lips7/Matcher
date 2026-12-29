from diagnose import *
def activation(v):
    counts=defaultdict(Counter)
    for r,d in read_counters(v):
        if r['api'] not in ('find_all_into','is_match'):continue
        a=counts[r['case']]
        a.update(d)
    return counts
def show():
    r=load('mixture','aa,off')
    noise=n.drift(r['aa'][0]);cells=r['off'][0]
    print('case words quads fb verify bytes candidate_pct fallback_pct off_pct')
    counts=activation('mixture')
    bylang=defaultdict(list);byfrac=defaultdict(list)
    for case,a in sorted(counts.items()):
        cohort={k:t for k,t in cells.items() if '/'+case+'/' in k}
        cpu=n.summarize(cohort,noise)[2]*100
        print(case,a['keys']//a['docs'],a['quads'],a['quadfallback'],a['quadverify'],a['view'],round(100*a['quadverify']/max(1,a['view']),2),round(100*a['quadfallback']/max(1,a['quads']),2),round(cpu,2))
        bylang[case[:2]].append(cpu);byfrac[case[-3:]].append(cpu)
    for summary in (bylang,byfrac):
        for k,values in sorted(summary.items()):print(k,*(round(x,2)for x in [math.expm1(statistics.mean(math.log1p(v/100)for v in values))*100,min(values),max(values)]))
if __name__=='__main__':show()
