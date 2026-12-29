#!/usr/bin/env python3
"""Regenerate independent UD controls with deterministic hash sampling."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import argparse
import re
import shutil

HERE = Path(__file__).resolve().parent
LANGS = {'de': 'de_gsd', 'en': 'en_ewt', 'es': 'es_ancora'}
BANDS = {'short': (12, 80), 'medium': (81, 160), 'long': (161, 600)}
FAMILIES = ('raw16', 'and32', 'veto64', 'mixed96', 'top97', 'short48')
APIS_FIRST = ('is_match', 'find')
APIS_ALL = ('match_ids_into', 'find_all_into')

def digest(text):
    return sha256(text.encode('utf-8')).digest()

def read_texts(path):
    out=[]
    for line in path.read_text(encoding='utf-8').splitlines():
        if line.startswith('# text = '):
            text=line[9:]
            if text.strip(): out.append(text)
    return out

def verify_sources(inputs):
    for row in (HERE/'source-inputs.sha256').read_text().splitlines():
        expected,name=row.split()
        actual=sha256((inputs/name).read_bytes()).hexdigest()
        if actual != expected:
            raise ValueError(f'input checksum mismatch: {name}')

def vocabulary(path):
    counts=Counter()
    with path.open(encoding='utf-8') as f:
        for line in f:
            if not line or line.startswith('#'): continue
            fields=line.rstrip('\n').split('\t')
            if len(fields)<2 or not fields[0].split('.')[0].isdigit(): continue
            word=fields[1].casefold()
            if word.isalpha(): counts[word]+=1
    order=lambda items: sorted(items,key=lambda w:(-counts[w],digest(w),w))
    long=order([w for w in counts if len(w.encode('utf-8'))>=4])
    short=order([w for w in counts if 1<=len(w.encode('utf-8'))<4])
    if len(long)<97 or len(short)<48:
        raise ValueError(f'insufficient vocabulary: long={len(long)}, short={len(short)}')
    return long,short,counts

def make_rules(long,short,family):
    if family=='raw16': return long[:16]
    if family=='and32':
        terms=long[16:48]
        return [f'{a}&{b}' for a,b in zip(terms[::2],terms[1::2])]
    if family=='veto64':
        terms=long[48:112]
        rules=[]
        for i,(a,b) in enumerate(zip(terms[::2],terms[1::2])):
            rules.append((rf'\b{a}\b~{b}',f'{a}~\\b{b}\\b')[i%2])
        return rules
    if family=='mixed96':
        terms=long[112:208]
        rules=[]
        for i,(a,b) in enumerate(zip(terms[::2],terms[1::2])):
            rules.append((rf'\b{a}\b&{b}',f'{a}&\\b{b}\\b')[i%2])
        return rules
    if family=='top97': return long[:97]
    if family=='short48': return short[:48]
    raise ValueError(family)

def terms(rule):
    return [t.replace(r'\b','') for t in re.split('[&~|]',rule)]

def sha(path): return sha256(path.read_bytes()).hexdigest()

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--inputs',type=Path,required=True,help='directory with the six pinned UD 2.16 train/test files')
    p.add_argument('--out',type=Path,required=True,help='independent panel root')
    a=p.parse_args(); inputs=a.inputs.resolve(); out=a.out.resolve()
    verify_sources(inputs)
    external=out/'data/external'; external.mkdir(parents=True,exist_ok=True)
    (out/'plans').mkdir(parents=True,exist_ok=True)
    first=[]; all_=[]; index=[]
    for lang,stem in LANGS.items():
        train=inputs/(stem+'-ud-train.conllu'); test=inputs/(stem+'-ud-test.conllu')
        long,short,_=vocabulary(train)
        seen={x.casefold() for x in read_texts(train)}
        test_texts=[]
        text_seen=set()
        for text in read_texts(test):
            key=text.casefold()
            if key not in seen and key not in text_seen:
                test_texts.append(text); text_seen.add(key)
        for band,(lo,hi) in BANDS.items():
            docs=sorted((x for x in test_texts if lo<=len(x.encode('utf-8'))<=hi),key=lambda x:(digest(x),x))[:12]
            if len(docs)<12: raise ValueError(f'{lang}/{band}: only {len(docs)} eligible UD test docs')
            for family in FAMILIES:
                case=f'{lang}-{band}-{family}'
                rules=make_rules(long,short,family)
                literals=[w for rule in rules for w in terms(rule)]
                unique=set(literals)
                if family in ('raw16','and32','veto64','mixed96'):
                    expected={'raw16':16,'and32':32,'veto64':64,'mixed96':96}[family]
                    if len(unique)!=expected or any(len(w.encode('utf-8'))<4 for w in unique):
                        raise ValueError(f'{case}: unexpected long literal set')
                if not any(w[0].isascii() for w in unique):
                    raise ValueError(f'{case}: missing ASCII initial')
                docpath=external/(case+'.docs'); rulepath=external/(case+'.rules')
                docpath.write_text('\n'.join(docs)+'\n',encoding='utf-8')
                rulepath.write_text('\n'.join(rules)+'\n',encoding='utf-8')
                folded=[d.casefold() for d in docs]
                covered=sum(any(w in d for w in unique) for d in folded)
                lengths=[len(d.encode('utf-8')) for d in docs]
                ascii_starts=sum(w[0].isascii() for w in unique)
                short_count=sum(len(w.encode('utf-8'))<4 for w in unique)
                min_literal=min(len(w.encode('utf-8')) for w in unique)
                max_literal=max(len(w.encode('utf-8')) for w in unique)
                index.append('\t'.join(map(str,[case,lang,band,family,len(docs),len(rules),len(unique),short_count,ascii_starts,min_literal,max_literal,min(lengths),max(lengths),covered,sha(docpath),sha(rulepath)])))
                for api in APIS_FIRST: first.append(f'external/{case}/{api}')
                for api in APIS_ALL: all_.append(f'external/{case}/{api}')
    for name,rows,seed in [('outside-first',first,71821),('outside-all',all_,91033)]:
        import random
        random.Random(seed).shuffle(rows)
        (out/'plans'/(name+'.txt')).write_text('\n'.join(rows)+'\n')
    (out/'index.tsv').write_text('case\tlanguage\tband\tfamily\tdoc_count\trule_count\tdistinct_literals\tshort_literals\tASCII_initials\tmin_literal_bytes\tmax_literal_bytes\tmin_doc_bytes\tmax_doc_bytes\tdocs_with_literal\tdocs_sha256\trules_sha256\n'+'\n'.join(index)+'\n')
    kind={'raw16':'literal','and32':'expression','veto64':'expression','mixed96':'mixed','top97':'literal','short48':'literal'}
    external_index=[]
    for row in index:
        fields=row.split('\t')
        external_index.append('\t'.join((fields[0],kind[fields[3]],fields[4],fields[5])))
    (external/'index.tsv').write_text('\n'.join(external_index)+'\n')
    files=sorted([p for p in out.rglob('*') if p.is_file() and p.name!='manifest.sha256' and p.relative_to(out).parts[0]!='checks'])
    (out/'manifest.sha256').write_text('\n'.join(f'{sha(q)}  {q.relative_to(out).as_posix()}' for q in files)+'\n')
    print(f'cases={len(index)} outside-first={len(first)} outside-all={len(all_)}')

if __name__=='__main__': main()
