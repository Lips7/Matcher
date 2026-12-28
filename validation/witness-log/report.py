from pathlib import Path
import sys,math,re,statistics
p=Path(__file__).parent
for path in sys.argv[1:]:
    data=[s.split() for s in (p/(path+'.log')).read_text().splitlines()[1:]]
    print(path,len(data))
    groups=[('all', '.*'), ('synth', 'syn-'), ('build','/build'), ('original','corpus-'), ('varied','varied'), ('external','external/..-')]
    groups += [(s,s) for s in ['syn-random','syn-prefix','syn-tokens','front','near','miss','middle','tail','alias','syn-.*-24-', 'syn-.*-64-', 'syn-.*-96-', 'syn-.*-144-', 'syn-.*-192-', 'long-midrank','long-infrequent','long-frequent','medium-midrank','medium-infrequent','medium-frequent','short-','is_match','find_any','/find$','/match_ids','/find_all','batch_']]
    for n,r in groups:
        a=[(float(d[1][:-1]),float(d[8]),float(d[4][:-1])) for d in data if re.search(r,d[0]) and (n=='build' or not d[0].endswith('/build'))]
        if not a:continue
        t,s,w=zip(*a)
        print(f'{n:>18s} n={len(a):>3} CPU {math.expm1(statistics.mean(math.log1p(k/100) for k in t))*100:+6.1f}% median {statistics.median(t):+6.1f}% worst {max(t):+6.1f}% wins {sum(k<-5 for k in t):>3} loss {sum(k>5 for k in t):>3} wall {math.expm1(-statistics.mean(math.log1p(k/100) for k in w))*100:+6.1f}%')
