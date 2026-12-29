#!/usr/bin/env python3
"""Cross original mixed dictionaries with held-out, intact UD 2.16 sentences.

Inputs are ordinary kit/challenge.py output plus kit/shift and kit/fetch_tier.py
source files. No matcher, timed worker, token rewriting, sentence packing, edits
or repetitions within a fixture are needed.
"""
from argparse import ArgumentParser
from collections import Counter,defaultdict
from functools import lru_cache
from hashlib import sha256
from pathlib import Path
import random,re

p=ArgumentParser(description=__doc__)
p.add_argument('--natural',type=Path,required=True,help='kit/challenge.py compounds directory')
p.add_argument('--shift-inputs',type=Path,required=True,help='kit/shift/fetch.py output directory')
p.add_argument('--tier-inputs',type=Path,required=True,help='kit/fetch_tier.py inputs directory')
p.add_argument('--repo',type=Path,required=True,help='9b9fdadf repository root')
p.add_argument('--out',type=Path,required=True)
args=p.parse_args()
source=args.natural/'external'
external=args.out/'data/external'
plans=args.out/'plans'
external.mkdir(parents=True,exist_ok=True)
plans.mkdir(parents=True,exist_ok=True)
digest=lambda text:sha256(text.encode('utf8')).digest()
table=dict(row.split('\t',1) for row in (args.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if row)
normalize=lambda text:''.join(table.get(c,c) for c in text)
assert all(table.values())
def text_of(path):
    with path.open(encoding='utf8') as stream:
        for line in stream:
            if line.startswith('# text = '):
                yield line[9:].removesuffix('\n')
SOURCES={
    'ar':('ar_padt','dev'), 'he':('he_htb','dev'), 'hi':('hi_hdtb','test'),
    'en':('en_ewt','test'), 'es':('es_ancora','test'), 'ru':('ru_gsd','dev')
}
LOCAL=('ar','he','hi')
@lru_cache(None)
def corpus(lang):
    name,split=SOURCES[lang]
    where=args.tier_inputs if split=='dev' else args.shift_inputs
    seen={s.casefold() for s in text_of(args.shift_inputs/(name+'-ud-train.conllu'))}
    prior='\n'.join(p.read_text() for p in sorted(source.glob(lang+'-*-head128.docs'))).casefold()
    rows=[]
    for text in text_of(where/f'{name}-ud-{split}.conllu'):
        folded=text.casefold()
        if not text or text!=' '.join(text.split()) or folded in seen or folded in prior:continue
        seen.add(folded)
        rows.append(text)
    return rows
# Select by provenance, byte length and language only. The two Latin
# controls distinguish the ASCII fast rejection from sparse script changes.
@lru_cache(None)
def docs(lang,band):
    selected=[]
    for text in corpus(lang):
        n=len(text.encode())
        if (12<=n<256 if band=='short' else 256<=n<1024):
            if lang=='en' and not text.isascii():continue
            if lang=='es' and text.isascii():continue
            selected.append(text)
    count=64 if band=='short' else 40
    result=sorted(selected,key=digest)[:count]
    assert len(result)==count,(lang,band,len(result))
    return result
def keys(rule):
    for term in re.split('[&~]',rule):
        word=re.sub(r'\{2,\}$','',term).removeprefix(r'\b').removesuffix(r'\b')
        assert word and not any(x in word for x in ('|','\\','{','}'))
        yield word
def lines(path,records):
    path.write_bytes(('\n'.join(records)+'\n').encode())
indices=[]
jobs=defaultdict(list)
summary=defaultdict(Counter)
stats=[]
fields='docs bytes ascii edits barrier cut lead term'.split()
stats.append('\t'.join(['case','context','documents','rank','size']+fields))
for il,lang in enumerate(LOCAL):
    # Every dictionary appears once locally and once in each pair of controls.
    # Alternate head and tail across script and size within each stratum.
    strata=[('local',lang,'short'),('local',lang,'medium'),
            ('ascii','en','short'),('latin','es','medium'),
            ('mapped','ru','short'),('away',LOCAL[(il+1)%3],'medium')]
    for i,(context,origin,band) in enumerate(strata):
        rows=docs(origin,band)
        for j,size in enumerate((128,512,2048)):
            rank=('head','tail')[(il+i+j)%2]
            name=f'ctx-{lang}-{rank}{size}-{context}-{origin}-{band}'
            path=source/f'{lang}-short-{rank}{size}.rules'
            rules=path.read_text().splitlines()
            assert len(rules)==size
            wordset={word for r in rules for word in keys(r)}
            assert all(not any(c.isascii() for c in w) and normalize(w)==w for w in wordset)
            alphabet=set(''.join(wordset))
            leads={w.encode()[0] for w in wordset}
            assert len(leads)<=3
            (external/f'{name}.rules').write_bytes(path.read_bytes())
            lines(external/f'{name}.docs',rows)
            indices.append(f'{name}\tmixed\t{len(rows)}\t{size}')
            for panel,apis in [('first',('is_match','find')),('all',('match_ids_into','find_all_into'))]:
                jobs[panel].extend(f'external/{name}/{api}' for api in apis)
            cnt=Counter(sets=1)
            for text in rows:
                changed={c for c in text if c in table}
                folded=normalize(text)
                lead=any(c.encode()[0] in leads for c in folded)
                cnt.update(dict(docs=1,bytes=len(text.encode()),ascii=int(text.isascii()),edits=int(folded!=text),
                    barrier=int(any(not table[c].isascii() for c in changed)),
                    cut=int(any(ord(c)>65535 or not alphabet.isdisjoint(table[c]) for c in changed)),
                    lead=int(lead),term=int(lead and any(w in folded for w in wordset))))
            stats.append('\t'.join([name,context,SOURCES[origin][0]+'-'+SOURCES[origin][1],rank,str(size)]+[str(cnt[k]) for k in fields]))
            summary[context+'-'+band]+=cnt
            summary['total']+=cnt
assert len(indices)==54
lines(external/'index.tsv',indices)
lines(args.out/'stats.tsv',stats)
for seed,panel in enumerate(('first','all'),start=70829):
    run=jobs[panel]
    assert len(run)==len(set(run))==108
    random.Random(seed).shuffle(run)
    lines(plans/f'context-{panel}.txt',run)
assert set(jobs['first']).isdisjoint(jobs['all'])
targets=[*sorted(external.iterdir()),*sorted(plans.glob('context-*.txt')),args.out/'stats.tsv']
lines(args.out/'manifest.sha256',[sha256(file.read_bytes()).hexdigest()+'  '+file.relative_to(args.out).as_posix() for file in targets])
print('stratum sets',*fields)
for tag,q in sorted(summary.items()):print(tag,q['sets'],*(q[k] for k in fields))
