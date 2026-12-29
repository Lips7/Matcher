"""Static upper-bound census for whole-dictionary BMP rows and alphabet widths."""
from collections import Counter,defaultdict
from pathlib import Path
import csv,re
from statistics import median
here=Path(__file__).resolve().parent
root=here.parents[2]
norm=str.maketrans(dict(line.split('\t') for line in (here/'trial/matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines()))
sources={'natural':'rethink/mine/compounds','unseen':'continuum/main/unseen/data','language':'continuum/unstable/language','case':'continuum/unstable/novel','shift':'ongoing/sixth/shift/data'}
totals=defaultdict(Counter)
samples=defaultdict(list)
for panel in ('natural-other','natural-cjk','unseen','language-s','novel-s','novel-hold-s','shift-medium','shift-short'):
    source={'novel':'case'}.get(panel.split('-')[0],panel.split('-')[0])
    path=here.parents[1]/'tenth/broad/runs'/f'{panel}-ends10.tsv'
    if not path.is_file():continue
    with path.open() as input:
        for row in csv.DictReader(input,delimiter='\t'):
            if row['side']!='1':continue
            _,name,api=row['cell'].split('/')
            if api.startswith('batch_'):continue
            samples[source,name,api].append(int(row['cpu_ns'])/int(row['passes'])/int(row['units_per_pass']))
costs=Counter()
for (source,name,api),vals in samples.items():
    costs[source,name]+=median(vals)
print('family name type width nKeys nAlphabet tableKiB docs chars eligible gaps opposite gapBytes cost remap scalarGate')
for family,sub in sources.items():
    path=root/sub/'external'
    for row in (path/'index.tsv').read_text().splitlines():
        name,kind,nd,nw=row.split('\t')
        lang,band,size=name.split('-',2)
        rules=(path/(name+'.rules')).read_text().splitlines()
        docs=(path/(name+'.docs')).read_text().splitlines()
        assert len(rules)==int(nw) and len(docs)==int(nd)
        if kind=='mixed':
            terms=[w.replace(r'\b','').removesuffix('{2,}') for s in rules for w in re.split(r'[~&|]',s)]
            remap=any(w.translate(norm)!=w for line in rules[::2] for w in re.split(r'[~&|]',line))
            words={w.translate(norm) for w in terms};docs=[d.translate(norm) for d in docs]
        elif kind=='literal':
            words=set(rules);remap=False
        else:raise ValueError(kind)
        chars=set(''.join(words));widths={len(ch.encode()) for ch in chars}
        prefixes={w[:i] for w in words for i in range(len(w))}
        size_bytes=4*len(prefixes)*(1+len(chars))
        width=next(iter(widths)) if len(widths)==1 else 0
        eligible=width in (2,3) and size_bytes<=2*1024*1024 and len(words)>=128
        counts=Counter(sets=1,cost=round(costs[family,name]))
        # A sufficient disjoint-scalar gate for Index::build. This does not force
        # the higher-level planner to choose it over an alias, prefix or byte DFA.
        used=set(); disjoint=0
        for w in sorted(words):
            if not used.intersection(w):used.update(w);disjoint+=1
        gate=eligible and disjoint>=4
        known=gaps=other=gap_bytes=0
        if eligible:
            for ch in ''.join(docs):
                if ch in chars:known+=1
                elif len(ch.encode())==width:gaps+=1
                else:other+=1;gap_bytes+=len(ch.encode())
            counts.update({f'n{width}':1,f'cost{width}':round(costs[family,name]),'known':known,'sameWidthGap':gaps,'otherWidth':other,'gapBytes':gap_bytes})
            counts['activeShape']+=int(gate and not remap)
            counts['remapped']+=int(remap)
            counts['scalarGate']+=int(gate)
            counts['stable2']+=int(gate and not remap and width==2)
            counts['stable3']+=int(gate and not remap and width==3)
            if gate and not remap:
                counts['eligibleCost']+=round(costs[family,name])
        for tag in (family,lang if family in ('natural','unseen') else None):
            if tag is not None:totals[tag].update(counts)
        print(family,name,kind,width,len(words),len(chars),size_bytes//1024,len(docs),known+gaps+other,known,gaps,other,gap_bytes,round(costs[family,name]),int(remap),int(gate))
fields='sets n2 n3 cost cost2 cost3 known sameWidthGap otherWidth gapBytes scalarGate remapped activeShape stable2 stable3 eligibleCost'.split()
print('group',*fields)
for tag,counts in sorted(totals.items()):print(tag,*(counts[k] for k in fields))
