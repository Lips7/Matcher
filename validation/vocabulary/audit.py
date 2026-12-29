#!/usr/bin/env python3
"""Offline proof, selector, input and hit-rate audit for frozen vocabulary panel."""
from __future__ import annotations
import csv
import hashlib
import importlib.util
import re
import sys
from collections import defaultdict
from pathlib import Path

sys.dont_write_bytecode = True
ROOT=Path('/workspace/scratch/ongoing/twelfth/vocabulary')
KIT=ROOT/'kit'; PREP=ROOT/'prepared'; DATA=PREP/'data/external'; OUT=ROOT/'audit'
HELD=Path('/workspace/scratch/ongoing/tenth/package/validation/held/source')
spec=importlib.util.spec_from_file_location('vocab_generator',KIT/'generate.py')
g=importlib.util.module_from_spec(spec); sys.modules[spec.name]=g; spec.loader.exec_module(g)
sys.path.insert(0,str(HELD))
from reference import check_case


def read_tsv(path):
    with path.open(encoding='utf-8',newline='') as f: return list(csv.DictReader(f,delimiter='\t'))
def write_tsv(path,head,rows):
    with path.open('w',encoding='utf-8',newline='') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n'); w.writerow(head); w.writerows(rows)
def require(ok,msg):
    if not ok: raise ValueError(msg)


def main():
    OUT.mkdir(parents=True,exist_ok=True)
    # Hash and provenance are checked before interpreting the benchmark data.
    for line in (PREP/'generated.sha256').read_text().splitlines():
        digest,rel=line.split('  ',1); require(hashlib.sha256((PREP/rel).read_bytes()).hexdigest()==digest, f'output hash: {rel}')
    pinned=g.pinned_inputs(Path('/workspace/Matcher'))
    expected=read_tsv(KIT/'expected.tsv'); expected_out=read_tsv(PREP/'expected.tsv')
    require((KIT/'expected.tsv').read_bytes()==(PREP/'expected.tsv').read_bytes(),'expected archive/table mismatch')
    require(len(expected)==216 and len({x['cell'] for x in expected})==216,'expected cell count/uniqueness')
    refs={x['case']:x for x in read_tsv(PREP/'reference.tsv')}; require(len(refs)==27,'case proof count')
    oldsplit={x['panel']:x for x in read_tsv(Path('/workspace/scratch/ongoing/eleventh/books/prepared/source-audit.tsv'))}
    mapblob=pinned[('map','normalize')]; mapping=dict(line.split('\t',1) for line in mapblob.decode().splitlines())
    translation=str.maketrans(mapping)
    training_dfs={}

    plan_cells={}
    for panel,ebook,source_panel in g.SPECS:
        paragraphs=g.body_paragraphs(pinned[('book',ebook)])
        cut=int(len(paragraphs)*.35); train,documents=paragraphs[:cut],paragraphs[cut:]
        old=oldsplit[source_panel]
        require(len(paragraphs)==int(old['unique_paragraphs']) and cut==int(old['train_paragraphs']),f'{panel}: reused paragraph split')
        require(g.sha('\n'.join(train))==old['train_sha256'] and g.sha('\n'.join(documents))==old['doc_partition_sha256'],f'{panel}: split digest')
        raw_pool,norm_pool,rawtf,rawdf,normtf,normdf=g.vocab(train,mapping)
        training_dfs[panel]=(rawdf,normdf)
        require(all(rawdf[x]==1 for x in raw_pool[:256]),f'{panel}: raw terms not df=1')
        require(all(normdf[x]==1 and x.translate(translation)==x for x in norm_pool[:256]),f'{panel}: normalized terms not stable df=1')
        for length in g.LENGTHS:
            canonical=pinned[('documents',f'{source_panel}-{length}')]
            docs=canonical.decode().splitlines(); require(len(docs)==len(set(docs))==12,f'{panel}/{length}: docs')
            # The windows in each dictionary-size pair must be byte-identical to the frozen source window.
            lens=sorted(len(x.encode()) for x in docs)
            target,tol={'short':(70,.30),'medium':(400,.25),'long':(4096,.12)}[length]
            require(all(target*(1-tol)<=n<=target*(1+tol) for n in lens),f'{panel}/{length}: size band')
            for n in g.RULE_COUNTS:
                name=f'{panel}-{length}-r{n}'; case='external/'+name
                rules=g.rules_for(n,raw_pool,norm_pool)
                rulepath=DATA/(name+'.rules'); docpath=DATA/(name+'.docs')
                require(rulepath.read_text().splitlines()==rules,f'{name}: rules differ from frozen selection')
                require(docpath.read_bytes()==canonical,f'{name}: docs differ from frozen window')
                stats=check_case('mixed',rules,docs,mapping)
                ref=refs.get(case); require(ref is not None,f'{name}: missing reference')
                require(tuple(map(str,stats))==(ref['bytes'],ref['matching_docs'],ref['hits'],ref['result_digest'],ref['rule_digest'],ref['proof']),f'{name}: independent reference mismatch')
                cells=[x for x in expected if x['cell'].startswith(case+'/')]
                require(len(cells)==8 and {x['proof'] for x in cells}=={ref['proof']} and {x['units_per_pass'] for x in cells}=={'12'},f'{name}: expected registration')
                plan_cells.setdefault(panel,set()).update(x['cell'] for x in cells)

    index=(DATA/'index.tsv').read_text().splitlines()
    require(len(index)==27 and all(not x.startswith('external/') and not x.startswith('case\t') for x in index),'index header/prefix/size')
    require(len(list(DATA.glob('*.rules')))==len(list(DATA.glob('*.docs')))==27,'exact fixture pair count')
    allwant={f'external/{p}-{l}-r{n}/{api}' for p,_,_ in g.SPECS for l in g.LENGTHS for n in g.RULE_COUNTS for api in g.APIS}
    require({x['cell'] for x in expected}==allwant,'selector cross product')
    for panel,_,_ in g.SPECS:
        plan=(PREP/'plans'/f'{panel}.txt').read_text().splitlines()
        require(len(plan)==len(set(plan))==72 and set(plan)=={x['cell'] for x in expected if x['panel']==panel},f'{panel}: plan')

    # Check dictionary metadata against the paired rule file, including all
    # raw/normalized terms. Do not use query-document answers to select terms.
    dmeta={x['case']:x for x in read_tsv(PREP/'dictionaries.tsv')}; require(len(dmeta)==27,'dictionary metadata coverage')
    for name,m in dmeta.items():
        panel=next(p for p,_,_ in g.SPECS if name.startswith(p+'-'))
        rawdf,normdf=training_dfs[panel]
        rules=(DATA/(name+'.rules')).read_text().splitlines(); n=int(m['rules'])
        raw=[]; norm=[]
        for i,r in enumerate(rules):
            a,op,b=re.split('([&~])',r)
            guarded=a.startswith(r'\b')
            if guarded: a=a[2:-2]
            (norm if i%2 else raw).extend((a,b))
            if i%2: require(a.translate(translation)==a and b.translate(translation)==b,name+': unstable normalized term')
        require(len(rules)==n and sum(x.startswith(r'\b') for x in rules)==n//2,name+': guards')
        require(sum('&' in x for x in rules)==sum('~' in x for x in rules)==n//2,name+': operators')
        require(all(rawdf[x]==1 for x in raw) and all(normdf[x]==1 for x in norm),name+': rarity metadata')
        require(hashlib.sha256((DATA/(name+'.rules')).read_bytes()).hexdigest()==m['rule_sha256'],name+': rule hash')
        require(hashlib.sha256((DATA/(name+'.docs')).read_bytes()).hexdigest()==m['docs_sha256'],name+': doc hash')

    case_rows=[]; summary=defaultdict(lambda:[0,0,0,0,0]); length=defaultdict(lambda:[0,0,0,0,0])
    for name,r in refs.items():
        casebase=name.removeprefix('external/')
        panel=next(p for p,_,_ in g.SPECS if casebase.startswith(p+'-'))
        length_name,rs=casebase[len(panel)+1:].split('-',1)
        n=int(rs[1:]); docs=12; md=int(r['matching_docs']); hits=int(r['hits']); slots=docs*n
        case_rows.append((panel,length_name,n,docs,int(r['bytes']),md,hits,slots,
                          f'{md/docs:.6f}',f'{hits/slots:.6f}',r['proof'],r['rule_digest']))
        s=summary[(panel,length_name,n)]; s[0]+=docs;s[1]+=md;s[2]+=hits;s[3]+=slots;s[4]+=1
        l=length[(length_name,n)];l[0]+=docs;l[1]+=md;l[2]+=hits;l[3]+=slots;l[4]+=1
    write_tsv(OUT/'case-proof-rates.tsv',('panel','length','rules','docs','bytes','nonempty_docs','oracle_rule_hits','doc_rule_slots','nonempty_doc_rate','oracle_rule_hit_density','proof','rule_digest'),case_rows)
    lrows=[]
    for (lname,n),(docs,md,hits,slots,cases) in sorted(length.items()):
        lrows.append((lname,n,cases,docs,md,hits,slots,f'{md/docs:.6f}',f'{hits/slots:.6f}'))
    write_tsv(OUT/'length-size-rates.tsv',('length','rules','cases','docs','nonempty_docs','oracle_rule_hits','doc_rule_slots','nonempty_doc_rate','oracle_rule_hit_density'),lrows)

    totaldocs=sum(v[0] for v in summary.values()); totalmatches=sum(v[1] for v in summary.values()); totalhits=sum(v[2] for v in summary.values()); totalslots=sum(v[3] for v in summary.values())
    rates=[]
    for lname,n,cases,docs,md,hits,slots,nr,density in lrows:
        rates.append(f'|{lname}|{n}|{nr}|{density}|')
    report=[
      '# Frozen vocabulary supplement audit','',
      '## Proof and layout','',
      '- All 27 cases and 216 selector IDs passed the cross-product check: three language panels, three fixed lengths, three dictionary sizes, and all eight single/batch contracts.',
      '- Every case has its exact rule/document pair. All 12 documents byte-match the pinned eleventh window for that language and length. The plans are headerless 72-cell files; the shared external index is headerless and has no `external/` prefix.',
      '- Training split hashes reproduce the frozen 35% paragraph partitions. Every selected raw and normalized term has training-paragraph document frequency one; normalized terms are stable under the pinned map. Rule counts, scopes, guards, operators and SHA-256 values match the dictionary audit.',
      '- Recomputed proof, rule digest and result digest match the independent `tenth/package/validation/held/source/reference.py` `check_case` for all 27 cases. Each proof is registered for all eight API cells with 12 units per pass.',
      '', '## Match profile after freezing','',
      f'- Across the 27 cases, {totalmatches}/{totaldocs} document-case pairs are nonempty ({totalmatches/totaldocs:.1%}); {totalhits}/{totalslots} rule/document slots are positive ({totalhits/totalslots:.1%}).',
      '- Rates by prose length and rule count (same underlying oracle across the eight output contracts):','',
      '|Length|Rules|Nonempty document rate|Oracle rule-hit density|','|---|---:|---:|---:|',*rates,'',
      '- The eight APIs have different return shapes, but this reference computes one common rule/document proof. The hit densities are oracle-level results, not API-specific output counts or performance measures.',
      '', '## Caveats','',
      '- Rare terms are chosen by training-split document frequency, which prevents using query-window answers to tune the selection. However, windows and training paragraphs come from the same work, so topic leakage remains.',
      '- Terms with training df=1 may be misspellings, names or archaic vocabulary; this panel is intentionally a rare-term stress supplement and does not represent ordinary user vocabulary.',
      '- Documents remain excerpts of one public-domain literary work per language. They do not cover conversational text, contemporary prose, or other genres.',
      '- Positive rates can differ by language/size because terms naturally recur unevenly. No post-generation hit-rate filter or selector replacement was applied.',
      '- The input rights notes are the embedded Project Gutenberg notices and provider representation; this audit does not make an independent legal finding or rights claim outside the United States.',
      '', 'The report and audit tables contain metadata and aggregate statistics only; they include no raw book or generated rule text.','']
    (OUT/'report.md').write_text('\n'.join(report),encoding='utf-8')
    print(f'PASS: 27 cases, 216 selectors, 27 independent oracle proofs; {totalmatches}/{totaldocs} nonempty document-case pairs')

if __name__=='__main__': main()
