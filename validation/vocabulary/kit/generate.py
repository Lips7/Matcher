#!/usr/bin/env python3
"""Freeze a rare-term supplement from pinned book training paragraphs and windows."""
from __future__ import annotations
import argparse
import bisect
import csv
import hashlib
import re
import struct
from collections import Counter
from pathlib import Path

KIT = Path(__file__).resolve().parent
ROOT = KIT.parent
BOOKS = Path('/workspace/scratch/ongoing/eleventh/books')
DEFAULT_OUT = ROOT / 'prepared'
DEFAULT_REPO = Path('/workspace/Matcher')
SPECS = (('vocab-fr','800','books-fr'), ('vocab-de','22367','books-de'), ('vocab-es','2000','books-es'))
LENGTHS = ('short','medium','long')
RULE_COUNTS = (24,128,512)
APIS = ('is_match','find','match_ids_into','find_all_into','batch_is_match','batch_find','batch_match_ids','batch_find_all')
FNV = 0xcbf29ce484222325


def sha(data: bytes | str) -> str:
    if isinstance(data,str): data=data.encode('utf-8')
    return hashlib.sha256(data).hexdigest()


def fold(h: int, blob: bytes) -> int:
    for b in blob: h=((h^b)*0x100000001b3)&0xffffffffffffffff
    return h


def q(n: int) -> bytes: return struct.pack('<Q',n)


def table(path: Path, rows):
    path.parent.mkdir(parents=True,exist_ok=True)
    with path.open('w',encoding='utf-8',newline='') as f:
        csv.writer(f,delimiter='\t',lineterminator='\n').writerows(rows)


def lines(path: Path, values):
    path.parent.mkdir(parents=True,exist_ok=True)
    path.write_bytes(('\n'.join(values)+'\n').encode('utf-8'))


def read_tsv(path):
    with path.open(encoding='utf-8',newline='') as f: return list(csv.DictReader(f,delimiter='\t'))


def pinned_inputs(repo: Path):
    results={}
    for row in read_tsv(KIT/'inputs.tsv'):
        base=BOOKS if row['base']=='books' else repo if row['base']=='repo' else None
        if base is None: raise ValueError(f"unknown input base {row['base']}")
        path=base/row['path']
        blob=path.read_bytes()
        if sha(blob)!=row['sha256']: raise ValueError(f"pinned source mismatch: {path}")
        results[(row['kind'],row['id'])]=blob
    return results


def body_paragraphs(blob: bytes):
    text=blob.decode('utf-8-sig')
    source_lines=text.splitlines()
    starts=[i for i,x in enumerate(source_lines) if x.startswith('*** START OF THE PROJECT GUTENBERG EBOOK')]
    ends=[i for i,x in enumerate(source_lines) if x.startswith('*** END OF THE PROJECT GUTENBERG EBOOK')]
    if len(starts)!=1 or len(ends)!=1 or starts[0]>=ends[0]: raise ValueError('bad Gutenberg markers')
    body='\n'.join(source_lines[starts[0]+1:ends[0]])
    paras=[]; seen=set()
    for block in re.split(r'\n\s*\n',body):
        text=re.sub(r'\s+',' ',block).strip()
        words=re.findall(r'[^\W\d_]+',text,flags=re.UNICODE)
        if len(words)<3 or sum(ch.isalpha() for ch in text)<20 or text in seen: continue
        seen.add(text); paras.append(text)
    return paras


def vocab(train: list[str], mapping: dict[str,str]):
    trans=str.maketrans(mapping)
    raw_tf=Counter(); raw_df=Counter(); norm_tf=Counter(); norm_df=Counter()
    for para in train:
        raw=[w for w in re.findall(r'[^\W\d_]+',para,flags=re.UNICODE)
             if w.isalpha() and len(w.encode('utf-8'))>=4]
        raw_tf.update(raw); raw_df.update(set(raw))
        normalized=[]
        for w in raw:
            nw=w.translate(trans)
            if nw.isalpha() and len(nw.encode('utf-8'))>=4 and nw.translate(trans)==nw:
                normalized.append(nw)
        norm_tf.update(normalized); norm_df.update(set(normalized))
    # This rule is frozen before any query-document proof is computed: take
    # document-frequency-one terms, then the least repeated (within paragraph)
    # and longest content words first, with a stable digest tie break.
    def order(tf,df):
        eligible=[w for w in tf if df[w]==1]
        eligible.sort(key=lambda w:(df[w],tf[w],-len(w.encode('utf-8')),sha('vocab-rare-v1\0'+w),w))
        return eligible,tf,df
    raw_words,raw_tf,raw_df=order(raw_tf,raw_df)
    norm_words,norm_tf,norm_df=order(norm_tf,norm_df)
    if len(raw_words)<256 or len(norm_words)<256:
        raise ValueError('not enough training-only df=1 terms for the largest dictionary')
    return raw_words,norm_words,raw_tf,raw_df,norm_tf,norm_df


def rules_for(n: int, raw_pool: list[str], norm_pool: list[str]):
    half=n//2; result=[]
    for i in range(n):
        normalized=i%2==1
        pool=norm_pool if normalized else raw_pool
        j=i//2
        a=pool[j]
        b=pool[(j+max(1,min(5,half-1)))%half]
        op='&' if j%2==0 else '~'
        guarded=i%4 in (0,3)
        result.append((r'\b'+a+r'\b' if guarded else a)+op+b)
    if len(result)!=n: raise ValueError('rule count mismatch')
    return result


def view(doc: str, mapping: dict[str,str]):
    out=[]; spans=[]; start=0
    for c in doc:
        end=start+len(c.encode('utf-8')); changed=mapping.get(c,c)
        if not changed: raise ValueError('normalization map deletes a scalar')
        out.append(changed); spans.extend([(start,end)]*len(changed)); start=end
    return ''.join(out),spans


def first(v,word,guard=False):
    text,spans=v
    def isword(pos): return 0<=pos<len(text) and (text[pos]=='_' or text[pos].isalnum())
    pos=text.find(word)
    while pos>=0:
        end=pos+len(word)
        if not guard or not (isword(pos-1) or isword(end)): return spans[pos][0],spans[end-1][1]
        pos=text.find(word,pos+1)
    return None


def check_case(rules,docs,mapping):
    parsed=[]
    for i,rule in enumerate(rules):
        a,op,b=re.split('([&~])',rule); guard=a.startswith(r'\b')
        if guard:
            if not a.endswith(r'\b'): raise ValueError('bad guard')
            a=a[2:-2]
        if not a.isalpha() or not b.isalpha() or a==b: raise ValueError('bad operand')
        rb=rule.encode(); meta=struct.pack('<HBQ',4 if i%2 else 0,1,len(rb))+rb
        parsed.append((a,guard,op,b,i%2==1,meta))
    d=fold(FNV,q(len(rules)))
    for i,p in enumerate(parsed): d=fold(d,struct.pack('<I',i)+p[-1])
    result=FNV; total=matches=hits=0
    for doc in docs:
        b=doc.encode(); total+=len(b); result=fold(result,q(len(b))+b)
        raw,norm=view(doc,{}),view(doc,mapping); found=[]
        for rid,(a,guard,op,b,nm,meta) in enumerate(parsed):
            left=first(norm if nm else raw,a,guard)
            if left is None: continue
            right=first(norm if nm else raw,b)
            if op=='&':
                if right is None: continue
                span=min(left[0],right[0]),max(left[1],right[1])
            else:
                if right is not None: continue
                span=left
            found.append(struct.pack('<IQQ',rid,*span)+meta)
        matches+=bool(found); hits+=len(found); result=fold(result,q(len(found))+b''.join(found))
    return total,matches,hits,f'{result:016x}',f'{d:016x}',f'{fold(d,q(result)):016x}'


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--repo',type=Path,default=DEFAULT_REPO)
    p.add_argument('--out',type=Path,default=DEFAULT_OUT)
    p.add_argument('--refresh-expected',action='store_true',help='explicitly refresh the archived proof table after a reviewed selection-rule change')
    a=p.parse_args(); repo=a.repo.resolve(); out=a.out.resolve()
    inputs=pinned_inputs(repo)
    map_blob=inputs[('map','normalize')]
    mapping=dict(line.split('\t',1) for line in map_blob.decode('utf-8').splitlines())
    old_audit=read_tsv(BOOKS/'prepared/source-audit.tsv')
    audit_by_panel={r['panel']:r for r in old_audit}
    external=out/'data/external'; plans=out/'plans'
    index=[]; expected=[('panel','cell','units_per_pass','proof')]
    refs=[('case','docs','bytes','matching_docs','hits','result_digest','rule_digest','proof')]
    docaudit=[('panel','length','docs','min_bytes','median_bytes','max_bytes','docs_sha256','ascii_case_changed','nonascii_case_changed')]
    split_audit=[('panel','ebook','paragraphs','train_paragraphs','document_paragraphs','train_sha256','training_only_df1_raw','training_only_df1_normalized','selection')]
    dict_audit=[('case','rules','raw_scope','normalized_scope','guarded','unguarded','and_rules','veto_rules','min_df_raw','max_df_raw','min_df_normalized','max_df_normalized','raw_changed_terms','normalized_stable_terms','rule_sha256','docs_sha256')]
    generated=[]
    for panel,ebook,source_panel in SPECS:
        paras=body_paragraphs(inputs[('book',ebook)])
        cutoff=int(len(paras)*.35); train,doc_paras=paras[:cutoff],paras[cutoff:]
        train_hash=sha('\n'.join(train)); doc_hash=sha('\n'.join(doc_paras))
        prior=audit_by_panel[source_panel]
        if len(paras)!=int(prior['unique_paragraphs']) or cutoff!=int(prior['train_paragraphs']) or train_hash!=prior['train_sha256'] or doc_hash!=prior['doc_partition_sha256']:
            raise ValueError(f'{panel}: fixed 35/65 paragraph split does not match frozen source audit')
        raw_pool,norm_pool,raw_tf,raw_df,norm_tf,norm_df=vocab(train,mapping)
        split_audit.append((panel,ebook,len(paras),cutoff,len(doc_paras),train_hash,
                            sum(df==1 for df in raw_df.values()),sum(df==1 for df in norm_df.values()),
                            'rare-v1: training-only df=1, byte-length>=4, tf ascending, byte-length descending, digest tie break'))
        for length in LENGTHS:
            doc_id=f'{source_panel}-{length}'
            docs=inputs[('documents',doc_id)].decode('utf-8').splitlines()
            if len(docs)!=12 or len(set(docs))!=12: raise ValueError(f'{panel}/{length}: bad pinned docs')
            sizes=sorted(len(d.encode('utf-8')) for d in docs)
            doc_bytes=inputs[('documents',doc_id)]
            trans=str.maketrans(mapping)
            ascii_change=sum(c.isascii() and mapping.get(c,c)!=c for d in docs for c in d)
            nonascii_change=sum(not c.isascii() and mapping.get(c,c)!=c for d in docs for c in d)
            docaudit.append((panel,length,12,min(sizes),sizes[len(sizes)//2],max(sizes),sha(doc_bytes),ascii_change,nonascii_change))
            for n in RULE_COUNTS:
                name=f'{panel}-{length}-r{n}'
                case='external/'+name
                rules=rules_for(n,raw_pool,norm_pool)
                rule_blob=('\n'.join(rules)+'\n').encode('utf-8')
                docs_blob=doc_bytes
                rules_path=external/(name+'.rules'); docs_path=external/(name+'.docs')
                rules_path.parent.mkdir(parents=True,exist_ok=True)
                rules_path.write_bytes(rule_blob); docs_path.write_bytes(docs_blob)
                generated.extend((rules_path,docs_path))
                index.append((name,'mixed',12,n))
                stats=check_case(rules,docs,mapping)
                refs.append((case,12,*stats))
                expected_proof=stats[-1]
                for api in APIS: expected.append((panel,case+'/'+api,12,expected_proof))
                half=n//2
                raw_terms=[w for i,r in enumerate(rules) if i%2==0 for w in (lambda pair:(pair[0][2:-2] if pair[0].startswith(r'\b') else pair[0],pair[2]))(re.split('([&~])',r))]
                normalized_terms=[w for i,r in enumerate(rules) if i%2==1 for w in (lambda pair:(pair[0][2:-2] if pair[0].startswith(r'\b') else pair[0],pair[2]))(re.split('([&~])',r))]
                dict_audit.append((name,n,half,half,n//2,n//2,n//2,n//2,
                                   min(raw_df[w] for w in raw_terms),max(raw_df[w] for w in raw_terms),
                                   min(norm_df[w] for w in normalized_terms),max(norm_df[w] for w in normalized_terms),
                                   sum(w.translate(trans)!=w for w in raw_terms),len(normalized_terms),sha(rule_blob),sha(docs_blob)))
        panel_cells=[f'external/{panel}-{length}-r{n}/{api}' for length in LENGTHS for n in RULE_COUNTS for api in APIS]
        if len(panel_cells)!=72: raise ValueError('bad panel cell count')
        lines(plans/(panel+'.txt'),sorted(panel_cells,key=lambda c:sha('vocab-order-v1\0'+c)))
        generated.append(plans/(panel+'.txt'))
    lines(external/'index.tsv',('\t'.join(map(str,r)) for r in index)); generated.append(external/'index.tsv')
    table(out/'source-audit.tsv',split_audit); table(out/'documents.tsv',docaudit); table(out/'dictionaries.tsv',dict_audit); table(out/'reference.tsv',refs)
    table(out/'expected.tsv',expected)
    generated.extend((out/'source-audit.tsv',out/'documents.tsv',out/'dictionaries.tsv',out/'reference.tsv',out/'expected.tsv'))
    archived=KIT/'expected.tsv'
    if archived.exists() and archived.read_bytes()!=(out/'expected.tsv').read_bytes():
        if not a.refresh_expected: raise ValueError('prepared proofs differ from frozen kit/expected.tsv')
        archived.write_bytes((out/'expected.tsv').read_bytes())
    elif not archived.exists(): archived.write_bytes((out/'expected.tsv').read_bytes())
    sums=[f'{sha(path.read_bytes())}  {path.relative_to(out)}' for path in sorted(generated)]
    lines(out/'generated.sha256',sums)
    print(f'Generated frozen rare-vocabulary panel: 3 languages, 27 cases, 216 cells; 12 fixed docs per case')

if __name__=='__main__': main()
