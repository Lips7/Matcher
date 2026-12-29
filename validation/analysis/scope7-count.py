"""Static 9b9fdadf stable scalar admissions and row opportunities, archived route cross-checks. No worker or timers."""
import argparse,csv,re,statistics
from pathlib import Path
from collections import Counter,defaultdict
root=Path(__file__).resolve().parent
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--repo',type=Path,default=Path('/workspace/Matcher'))
p.add_argument('--natural',type=Path,default=Path('/workspace/scratch/rethink/mine/compounds'))
p.add_argument('--analysis6',type=Path,default=root.parent/'sixth')
p.add_argument('--activation',type=Path,default=root.parent/'diagnosis/notes/final-activation.txt')
p.add_argument('--runs',type=Path,default=root.parent/'sixth/final/runs')
a=p.parse_args()
trans=dict(s.split('\t',1) for s in (a.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if s)
assert all(trans.values())
norm=lambda text: ''.join(trans.get(c,c) for c in text)
def words(rule):
    for part in re.split('[&~]',rule):
        token=re.sub(r'\{[0-9,]+\}$','',part).removeprefix(r'\b').removesuffix(r'\b')
        assert token and not any(c in token for c in '\\{}|'),token
        yield token
def table(path):
    with path.open() as f:
        yield from csv.DictReader(f,delimiter=' ')
activation={row['case']:row for row in table(a.activation)}
trace={(r['case'],r['api']):Counter({k:int(v) for k,v in r.items() if k not in ('case','api')}) for suffix in ('other','cjk') for r in table(a.analysis6/f'miss-holdout-{suffix}.txt')}
folder=a.natural/'external'
costs=defaultdict(list)
for panel in ('natural-other','natural-other-batch','natural-cjk','natural-cjk-batch'):
    with (a.runs/f'{panel}-stack6.tsv').open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            if row['side']!='1':continue
            kind,case,api=row['cell'].split('/')
            assert kind=='external'
            costs[case,api].append(int(row['cpu_ns'])/int(row['passes'])/int(row['units_per_pass']))
cost={k:statistics.median(samples) for k,samples in costs.items()}
summaries=defaultdict(Counter)
per_case=defaultdict(Counter)
routes=Counter(); trigger_keys=defaultdict(list); dense=defaultdict(list)
aliases=defaultdict(list)
def row_metrics(doc,letters,starts):
    cut=next((i for i,c in enumerate(doc) if c in trans and (ord(c)>65535 or not trans[c] or not letters.isdisjoint(trans[c]))),None)
    skip=next((i for i,c in enumerate(doc) if c.encode()[0] in starts),len(doc))
    return Counter(rows=1,bytes=len(doc.encode()),chars=len(doc),cut=int(cut is not None),skip=skip,
                   edits=int(doc!=norm(doc)),barrier=int(any(c in trans and not trans[c].isascii() for c in doc)))
for row in (folder/'index.tsv').read_text().splitlines():
    case,scope,nd,nw=row.split('\t')
    lang,band,rank=case.split('-')
    assert scope=='mixed'
    rules=(folder/f'{case}.rules').read_text().splitlines()
    docs=(folder/f'{case}.docs').read_text().splitlines()
    assert len(docs)==int(nd) and len(rules)==int(nw)
    mid=case.replace('-short-','-medium-').replace('-long-','-medium-')
    assert (folder/f'{mid}.rules').read_text().splitlines()==rules
    model=activation[mid]
    raw=set(t for s in rules[::2] for t in words(s))
    folded=set(norm(t) for s in rules[1::2] for t in words(s))
    stable=all(t==norm(t) for t in raw)
    assert stable==(model['plan']=='stable')
    mode='remap' if not stable else ('scalar' if model['index']=='leads' else 'prefix')
    routes[mode]+=1
    if mode!='scalar':continue
    keys=raw|folded
    assert not any('\\b' in s for s in rules[1::2])
    assert all(t==norm(t) and all(not c.isascii() and ord(c)<=65535 for c in t) for t in keys)
    chars=set(''.join(keys)); leads={t.encode()[0] for t in keys}; assert len(leads)<=3
    q=[row_metrics(t,chars,leads) for t in docs]
    total=sum(q,Counter())
    for api in ('match_ids_into','find_all_into'):
        c=trace[case,api]
        assert not c['alias'] and not c['prefix']
        assert c['calls']==len(docs) and c['steps']==total['chars']-total['skip'], (case,c,total)
    retained=4*(len(chars)+1)*len({w[:i] for w in keys for i in range(len(w))})
    assert retained<=2<<20
    if band=='short':
        dense[lang].append(retained)
        trigger_keys[lang].append(sum(ord(c)<=65535 and not chars.isdisjoint(v) for c,v in trans.items()))
        # Count Cartesian products of one-scalar preimages. Expansions excluded.
        options=Counter(v for k,v in trans.items() if len(v)==1 and k!=v)
        aliases[lang].append(sum(__import__('math').prod(1+options[c] for c in w) for w in keys))
    if band=='long':continue
    total['cases']=1
    total['witness']=sum(r['bytes']<256 for r in q)
    total['first']=sum(r['bytes']<1024 for r in q)
    total['full']=sum(r['bytes']<4096 for r in q)
    for tag in ['all',lang,band,lang+'-'+band]:
        summaries[tag]+=total
    for api in ('is_match','find','match_ids_into','find_all_into'):
        limit={'is_match':256,'find':1024}.get(api,4096)
        admitted=sum((r for r in q if r['bytes']<limit),Counter())
        admitted['cells']=int(bool(admitted['rows']))
        admitted['source_rows']=len(q)
        admitted['traced_steps']=trace[case,api]['steps']
        for tag in [api,'total',band+'-'+api]:
            per_case[tag]+=admitted
print('Natural fixture count by index',dict(routes))
print('language min/max scalar transition bytes, trigger BMP keys, single-output aliases including identity')
for lang in sorted(dense):
    print(lang,*(v for d in [dense,trigger_keys,aliases] for v in [min(d[lang]),max(d[lang])]))
def printsum(dataset,keys):
    print('label',*keys)
    for tag,row in sorted(dataset.items()):
        print(tag,*(row[k] for k in keys))
printsum(summaries,'cases rows bytes chars skip edits barrier cut witness first full'.split())
printsum(per_case,'cells source_rows rows bytes chars cut traced_steps'.split())
print('stack6 median ns/doc sum over cells, eligible contracts and lengths only, including frontier candidates')
for batch in [False,True]:
    for lens in [['short'],['medium'],['short','medium'],['short','medium','long']]:
        allcells={k:v for k,v in cost.items() if k[1].startswith('batch_')==batch and k[0].split('-')[1] in lens}
        other={k:v for k,v in allcells.items() if k[0].split('-')[0] not in ('zh','ja','ko')}
        sub={k:v for k,v in other.items() if k[0].split('-')[0] in dense and '-long-' not in k[0] and not ('-medium-' in k[0] and k[1].endswith('is_match'))}
        unit=lambda x: sum(x.values())
        print('batch' if batch else 'single','+'.join(lens),len(sub),len(other),len(allcells),f'{unit(sub):.1f}/{unit(other):.1f}/{unit(allcells):.1f}',f'{unit(sub)/unit(other):.2%}',f'{unit(sub)/unit(allcells):.2%}')
