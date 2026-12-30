#!/usr/bin/env python3
"""Privacy-preserving, standard-library audit of the prepared Lips7 corpus."""
from collections import Counter, defaultdict
from pathlib import Path
import csv, hashlib, itertools, statistics, sys

BASE = Path('/workspace/scratch/ongoing/twentyfifth')
PREP = BASE / 'scope' / 'prepared'
NOVEL = Path('/workspace/scratch/continuum/unstable/novel/external')
UNSEEN = Path('/workspace/scratch/continuum/main/unseen/data/external')
MAP = Path('/workspace/Matcher/matcher_rs/process_map/NORMALIZE.txt')
OUT = BASE / 'audit'

def sha(b): return hashlib.sha256(b).hexdigest()
def pct(n, d): return 100.0*n/d if d else 0.0
def med(xs): return statistics.median(xs) if xs else 0

def read_index(root):
    with (root/'index.tsv').open(encoding='utf-8', newline='') as f:
        return list(csv.reader(f, delimiter='\t'))

def main():
    normalize = {}
    for line in MAP.read_text(encoding='utf-8').splitlines():
        a, b = line.split('\t', 1); normalize[a] = b
    rows=[]; aggregate=defaultdict(lambda: Counter()); vocabs={}; docs_by={}; checks=Counter()
    source_rows={}
    with (PREP/'source.tsv').open(encoding='utf-8', newline='') as f:
        for r in csv.reader(f, delimiter='\t'): source_rows[(r[0],r[1])] = r
    cross_rows=[]
    with (PREP/'cross.tsv').open(encoding='utf-8', newline='') as f:
        cross_rows=list(csv.reader(f, delimiter='\t'))
    manifest=[]
    for line in (PREP/'generated.sha256').read_text().splitlines():
        digest, name = line.split('  ',1); manifest.append((digest,name))
    expected={name:digest for digest,name in manifest}
    external=PREP/'data'/'external'
    for kind, root in [('novel',NOVEL),('unseen',UNSEEN)]:
        for name,family,num,size in read_index(root):
            lang,band,scale=name.split('-')
            docs=(root/(name+'.docs')).read_bytes(); rules=(root/(name+'.rules')).read_bytes()
            raw_lines=rules.decode('utf-8').splitlines()
            terms=([__import__('re').split('[~|{]',w.replace('\\b',''))[0] for w in raw_lines]
                   if kind=='novel' else raw_lines)
            doc_lines=docs.decode('utf-8').splitlines()
            key=(kind,name)
            checks['source_rows'] += key in source_rows
            if key in source_rows:
                sr=source_rows[key]
                checks['source_hash_matches'] += (sr[2],sr[3],sr[4])==(sha(rules),sha(docs),sha(('\n'.join(terms)+'\n').encode()))
            checks['declared_line_counts'] += (len(raw_lines)==int(size) and len(doc_lines)==int(num))
            checks['unique_source_vocab'] += len(terms)==len(set(terms))
            vocabs[key]=set(terms); docs_by[key]=docs
            # Cheap surface and normalization probes. Text and terms stay in memory.
            doc_text='\n'.join(doc_lines)
            norm_doc=''.join(normalize.get(c,c) for c in doc_text)
            changed_doc=sum(normalize.get(c,c)!=c for c in doc_text)
            changed_terms=sum(sum(normalize.get(c,c)!=c for c in t) for t in terms)
            raw_hits=sum(t in doc_text for t in terms)
            norm_hits=sum(''.join(normalize.get(c,c) for c in t) in norm_doc for t in terms)
            dup_docs=len(doc_lines)-len(set(doc_lines))
            a=aggregate[(kind,band,scale)]
            a['conditions']+=1; a['doc_lines']+=len(doc_lines); a['terms']+=len(terms)
            a['doc_chars']+=sum(map(len,doc_lines)); a['term_chars']+=sum(map(len,terms))
            a['dup_doc_lines']+=dup_docs; a['raw_hits']+=raw_hits; a['norm_hits']+=norm_hits
            a['term_changed']+=sum(any(normalize.get(c,c)!=c for c in t) for t in terms)
            a['terms_changed_chars']+=changed_terms; a['doc_changed_chars']+=changed_doc
            a['doc_chars_total']+=len(doc_text); a['term_chars_total']+=sum(map(len,terms))
            # All four prepared editions should preserve the source docs; rules are the vocabulary book.
            for variant in ('literal','expression','normalize','mixed'):
                label=f'{name}-{variant}'
                for suffix, blob in [('docs',docs), ('rules', ('\n'.join(terms)+'\n').encode())]:
                    fn=f'{label}.{suffix}'; p=external/fn
                    checks['prepared_file_exists'] += p.is_file()
                    if p.is_file():
                        content=p.read_bytes()
                        checks['prepared_bytes_match'] += content==blob
                        checks['manifest_entries'] += expected.get(fn)==sha(content)
                        checks['manifest_file_count'] += fn in expected
    # Pairwise vocabulary relatedness within each source and language; no pair details emitted.
    pair_stats=defaultdict(list); text_pairs=defaultdict(list)
    keys=list(vocabs)
    for x,y in itertools.combinations(keys,2):
        k1,n1=x; k2,n2=y
        l1=n1.split('-')[0]; l2=n2.split('-')[0]
        if k1!=k2 or l1!=l2: continue
        i=len(vocabs[x]&vocabs[y]); u=len(vocabs[x]|vocabs[y])
        pair_stats[k1].append((pct(i,u), i, min(len(vocabs[x]),len(vocabs[y]))))
        dx=set(docs_by[x].decode('utf-8').splitlines()); dy=set(docs_by[y].decode('utf-8').splitlines())
        du=len(dx|dy); text_pairs[k1].append((pct(len(dx&dy),du), docs_by[x]==docs_by[y]))
    with (OUT/'results.tsv').open('w',encoding='utf-8',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n')
        w.writerow(['kind','length_band','scale','conditions','mean_terms','mean_doc_lines','mean_doc_chars','duplicate_doc_line_pct','raw_surface_term_pct','normalized_surface_term_pct','terms_with_normalization_pct','doc_chars_changed_pct','term_chars_changed_pct'])
        for (kind,band,scale),a in sorted(aggregate.items()):
            w.writerow([kind,band,scale,a['conditions'],f"{a['terms']/a['conditions']:.2f}",f"{a['doc_lines']/a['conditions']:.2f}",f"{a['doc_chars']/a['conditions']:.2f}",f"{pct(a['dup_doc_lines'],a['doc_lines']):.3f}",f"{pct(a['raw_hits'],a['terms']):.2f}",f"{pct(a['norm_hits'],a['terms']):.2f}",f"{pct(a['term_changed'],a['terms']):.2f}",f"{pct(a['doc_changed_chars'],a['doc_chars_total']):.4f}",f"{pct(a['terms_changed_chars'],a['term_chars_total']):.4f}"])
    with (OUT/'checks.tsv').open('w',encoding='utf-8',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n'); w.writerow(['check','passed','total'])
        for name,total in [('source_rows',144),('source_hash_matches',144),('declared_line_counts',144),('unique_source_vocab',144),('prepared_file_exists',1152),('prepared_bytes_match',1152),('manifest_entries',1152),('manifest_file_count',1152)]:
            w.writerow([name,checks[name],total])
    with (OUT/'relatedness.tsv').open('w',encoding='utf-8',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n'); w.writerow(['kind','same_language_pairs','median_vocab_jaccard_pct','vocab_pairs_jaccard_ge_50_pct','exact_doc_duplicate_pairs','median_doc_line_jaccard_pct','doc_pairs_jaccard_ge_50_pct'])
        for kind,ps in sorted(pair_stats.items()):
            ts=text_pairs[kind]
            w.writerow([kind,len(ps),f'{med([p[0] for p in ps]):.2f}',f'{pct(sum(p[0]>=50 for p in ps),len(ps)):.2f}',sum(p[1] for p in ts),f'{med([p[0] for p in ts]):.2f}',f'{pct(sum(p[0]>=50 for p in ts),len(ts)):.2f}'])
    print('conditions',len(cross_rows),'aggregate strata',len(aggregate),'normalization mappings',len(normalize),'checks',dict(checks))

if __name__=='__main__': main()
