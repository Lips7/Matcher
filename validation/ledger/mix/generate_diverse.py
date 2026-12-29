#!/usr/bin/env python3
"""Build deterministic cross-script external docs, indexes, and 192-cell plans."""
from pathlib import Path
import hashlib
import unicodedata

MAIN = Path('/workspace/scratch/continuum/main')
OUT = Path('/workspace/scratch/continuum/ledger/mix/external')
LANGS = ('zh','ja','ko','hi','he','el','ar','ru')
SIZES = ('short','medium','long')
OPS = ('is_match','find','match_ids_into','find_all_into')
PREFACES = (
    'Note: consider this multilingual passage. ',
    'Context: a mixed-script document begins here. ',
    'Record: compare these language fragments. ',
    'Example: this paragraph crosses writing systems. ',
)

def lines(path):
    return [x.strip() for x in path.read_text(encoding='utf-8').splitlines() if x.strip()]

def non_latin(s):
    return any(unicodedata.category(c).startswith('L') and 'LATIN' not in unicodedata.name(c, '') for c in s)

def take_letters(s, limit):
    out=[]
    for c in s:
        out.append(c)
        if len(out) >= limit: break
    return ''.join(out)

def build_doc(lang, size, sources, away):
    source_langs=[l for l in LANGS if l != lang] if away else list(LANGS)
    # Use stable, separated source languages. In the primary panel, retain target-language
    # passages; in the away panel, every passage is drawn from a different language.
    if away: chosen=source_langs[(LANGS.index(lang)+1)%len(source_langs):]
    else: chosen=source_langs
    if away:
        chosen=[l for l in LANGS if l != lang]
    li=LANGS.index(lang)
    count=len(sources[lang])
    rows=[]
    for i in range(count):
        picked=[chosen[(i + li + k*3) % len(chosen)] for k in range(3)]
        snippets=[sources[l][(i*(2*k+5)+li) % len(sources[l])] for k,l in enumerate(picked)]
        budget=(len(snippets[0])+len(snippets[1])+len(snippets[2]))//3 + 20
        width=max(12,budget//3)
        mixed=' / '.join(take_letters(s,width) for s in snippets)
        if i % 2: mixed=PREFACES[(i//2+li)%len(PREFACES)] + mixed
        rows.append(mixed)
    return ('\n'.join(rows)+'\n').encode('utf-8'), count

OUT.mkdir(parents=True, exist_ok=True)
index=[]
for panel, away in (('diverse',False),('diverse-away',True)):
    plan=[]
    for lang in LANGS:
        for size in SIZES:
            sources={l:lines(MAIN/'vocab/external'/f'{l}-{size}-head256.docs') for l in LANGS}
            for n in (256,2048):
                key=f'{lang}-{size}-{"away" if away else "cross"}{n}'
                doc,count=build_doc(lang,size,sources,away)
                (OUT/f'{key}.docs').write_bytes(doc)
                rule_src=MAIN/'vocab/external'/f'{lang}-short-head{n}.rules'
                (OUT/f'{key}.rules').write_bytes(rule_src.read_bytes())
                index.append(f'{key}\tliteral\t{count}\t{n}')
                for op in OPS: plan.append(f'external/{key}/{op}')
    assert len(plan)==192 and len(set(plan))==192
    (MAIN/'plans'/f'{panel}.txt').write_text('\n'.join(plan)+'\n',encoding='utf-8')
(OUT/'index.tsv').write_text('\n'.join(index)+'\n',encoding='utf-8')

for p in sorted(OUT.glob('*.docs')):
    for i,row in enumerate(p.read_text(encoding='utf-8').splitlines()):
        assert non_latin(row), (p,i)
        if i % 2: assert row.startswith(PREFACES[(i//2+LANGS.index(p.name[:2]))%len(PREFACES)])
assert len(list((MAIN/'plans').glob('diverse*.txt')))==2
print(f'primary={MAIN/"plans/diverse.txt"} away={MAIN/"plans/diverse-away.txt"} each=192 cells docs=96 rules=96')
