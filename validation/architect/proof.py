"""Count a sufficient condition for resolving the first range in simple raw conjunction fixtures."""
from collections import defaultdict
from pathlib import Path
import re

flow = Path(__file__).resolve().parent.parents[1] / 'flow'
print('case', 'docs', 'proved_through_512', sep='\t')
for lang in ['de','es','en','fr','it','nl']:
    root = flow / ('data' if lang in ('de','es','en') else 'confirm-log/work/data') / 'external'
    for size in ['medium','long']:
        case = f'{lang}-{size}-logic'
        rules = [re.split(b'([&~])', line) for line in (root/f'{case}.rules').read_bytes().splitlines()]
        terms = {t for a,_,b in rules for t in (a,b)}
        positives = {a for a,_,_ in rules} | {b for _,op,b in rules if op==b'&'}
        width=max(map(len,terms))
        docs=(root/f'{case}.docs').read_bytes().splitlines()
        settled=0
        for text in docs:
            first={t:text.find(t) for t in terms if t in text}
            earliest=min((i for t,i in first.items() if t in positives),default=-1)
            choices = [
                max(first[a]+len(a),first[b]+len(b)) for a,op,b in rules
                if op==b'&' and a in first and b in first and min(first[a],first[b])==earliest
            ]
            if not choices:continue
            end=min(choices)
            if end+width<=512 and all(
                op==b'&' or first.get(a)!=earliest or (b in first and first[b]+len(b)<=end)
                for a,op,b in rules
            ):
                settled+=1
        print(case,len(docs),settled,sep='\t')
