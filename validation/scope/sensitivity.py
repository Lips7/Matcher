"""Use a different pair to estimate timing weights, keeping CPU weights for both clocks."""
from report import data, root, gmean
from collections import defaultdict
from pathlib import Path
import csv,math,statistics as st
def aggregate(rows):
    # A raw timing that enters the denominator of a ratio should not set that
    # same observation's weight. Reconstruct controls, independent across pairs.
    grouped=defaultdict(list)
    for r in rows:
        grouped[r['mode'],r['variant'],r['clock'],r['fixture'],r['api']].append(r)
    assert all(len(v)==1 for v in grouped.values())
    weights={}
    for f in (root/'runs').glob('*.tsv'):
        with f.open() as file:
            for r in csv.DictReader(file,delimiter='\t'):
                if r['variant']!='literal':continue
                key=r['name'],r['api'],int(r['pair']),int(r['side'])
                weights.setdefault(key,[]).append(float(r['cpu_ns'])/int(r['passes'])/int(r['docs']))
    report=defaultdict(list)
    for (mode,kind,clock,name,op),[r] in grouped.items():
        api=('batch_'+op if mode=='batch' else op+('_into' if op in ('find_all','match_ids') else ''))
        w=[gmean(st.fmean(weights[name,api,p,i]) for i in (0,4)) for p in (0,1)]
        for group in ['all',r['length'],op,r['length']+'/'+op,r['family']]:
            report[mode,kind,clock,group].append((w[1],r['forward'],w[0],r['reverse'],r['src']))
    def factor(z):
        a,b=(math.fsum(r[i]*r[i+1] for r in z)/math.fsum(r[i] for r in z) for i in (0,2))
        return gmean((a,b)),a,b
    print('mode contract clock subset cells sources cross_fit first reversed omit_min omit_max')
    for k,z in sorted(report.items()):
        src={r[4] for r in z}
        if len(src)<2:continue
        omitted=[factor([r for r in z if r[4]!=s])[0] for s in src]
        print(*k,len(z),len(src),*(f'{a-1:+.2%}' for a in (*factor(z),min(omitted),max(omitted))))
if __name__=='__main__':aggregate(list(data()))
