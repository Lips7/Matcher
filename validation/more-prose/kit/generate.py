#!/usr/bin/env python3
"""Prepare disjoint prose windows with paired frequent and rare r512 rules."""
from __future__ import annotations
import argparse, bisect, csv, hashlib, importlib.util, re, struct, sys
from collections import Counter
from pathlib import Path

ROOT=Path(__file__).resolve().parent.parent
KIT=ROOT/'kit'
BOOKS=Path('/workspace/scratch/ongoing/eleventh/books')
VOCAB=Path('/workspace/scratch/ongoing/twelfth/vocabulary')
DEFAULT_REPO=Path('/workspace/Matcher')
SPECS=(('fr','800','books-fr'),('de','22367','books-de'),('es','2000','books-es'))
LENGTHS=(('short',70,.30),('medium',400,.25),('long',4096,.12))
RULE_COUNTS=(24,128,512)
APIS=('is_match','find','match_ids_into','find_all_into','batch_is_match','batch_find','batch_match_ids','batch_find_all')
WANTED=80


def sha(b:bytes|str)->str:
    if isinstance(b,str): b=b.encode('utf-8')
    return hashlib.sha256(b).hexdigest()

def fold(h:int,b:bytes)->int:
    for x in b: h=((h^x)*0x100000001b3)&0xffffffffffffffff
    return h

def q(n:int)->bytes: return struct.pack('<Q',n)

def read_tsv(path:Path):
    with path.open(encoding='utf-8',newline='') as f: return list(csv.DictReader(f,delimiter='\t'))

def table(path:Path,rows):
    path.parent.mkdir(parents=True,exist_ok=True)
    with path.open('w',encoding='utf-8',newline='') as f: csv.writer(f,delimiter='\t',lineterminator='\n').writerows(rows)

def write_lines(path:Path,values):
    path.parent.mkdir(parents=True,exist_ok=True)
    path.write_bytes(('\n'.join(values)+'\n').encode())

def load_book_kit():
    p=BOOKS/'kit/generate.py'; spec=importlib.util.spec_from_file_location('book_kit_generate',p)
    mod=importlib.util.module_from_spec(spec); spec.loader.exec_module(mod); return mod

def nearest_candidates(stream:bytes,target:int,tolerance:float):
    low=max(1,int(target*(1-tolerance))); high=int(target*(1+tolerance)); total=len(stream)
    tokens=[(m.start(),m.end()) for m in re.finditer(rb'\S+',stream)]
    starts=[a for a,_ in tokens]; ends=[b for _,b in tokens]
    found={}
    for start in starts:
        l=bisect.bisect_left(ends,start+low); r=bisect.bisect_right(ends,min(total,start+high))
        if l>=r: continue
        eidx=min(range(l,r),key=lambda j:(abs(ends[j]-(start+target)),ends[j]))
        end=ends[eidx]
        if low<=end-start<=high: found[(start,end)]=None
    return sorted(found)

def preferred_ranges(paragraphs,length,target,tolerance):
    low=max(1,int(target*(1-tolerance))); high=int(target*(1+tolerance))
    out={}; base=0
    for para in paragraphs:
        blob=para.encode('utf-8')
        matches=[]
        for m in re.finditer(r'[^.!?…]+[.!?…]+["\'»”’)]*|[^.!?…]+$',para):
            piece=m.group(0).strip()
            if not piece: continue
            left=m.start()+len(m.group(0))-len(m.group(0).lstrip())
            right=left+len(piece)
            a=len(para[:left].encode('utf-8')); b=len(para[:right].encode('utf-8'))
            matches.append((a,b))
        if length=='short':
            # Whole sentence messages are preferred; a wider 42..119-byte
            # envelope accommodates natural sentence variation around 70.
            for a,b in matches:
                if 42<=b-a<=119: out[(base+a,base+b)]='whole-sentence'
        elif length=='medium':
            if low<=len(blob)<=high: out[(base,base+len(blob))]='whole-paragraph'
            # If a paragraph is longer or shorter, preserve sentence boundaries
            # by collecting adjacent sentences within the same paragraph.
            for i,(a,_) in enumerate(matches):
                for j in range(i,min(len(matches),i+12)):
                    end=matches[j][1]
                    if low<=end-a<=high: out[(base+a,base+end)]='sentence-paragraph'
                    if end-a>high: break
        base+=len(blob)+1
    return out

def overlaps(r,blocked): return any(r[0]<b and r[1]>a for a,b in blocked)

def choose_windows(stream:bytes,paragraphs:list[str],target:int,tolerance:float,panel:str,length:str,blocked:list[tuple[int,int]],wanted:int):
    preferred=preferred_ranges(paragraphs,length,target,tolerance)
    token_candidates=nearest_candidates(stream,target,tolerance)
    preferred_sorted=sorted(preferred); preferred_starts=[x[0] for x in preferred_sorted]
    token_starts=[x[0] for x in token_candidates]
    selected=[]; kinds=[]; hashes=set(); total=len(stream)
    def usable(r):
        if overlaps(r,blocked): return False
        blob=stream[r[0]:r[1]]
        return sha(blob) not in hashes
    def nearest_free(pool,starts,goal):
        if not pool: return None
        i=bisect.bisect_left(starts,goal); left=i-1; right=i; possible=[]
        while left>=0:
            r=pool[left]
            if usable(r): possible.append(r); break
            left-=1
        while right<len(pool):
            r=pool[right]
            if usable(r): possible.append(r); break
            right+=1
        return min(possible,key=lambda r:(abs(r[0]-goal),abs((r[1]-r[0])-target),sha(f'{panel}:{length}:{r[0]}:{r[1]}'))) if possible else None
    # Select near evenly spaced source positions. Each choice is a whole
    # token-aligned source slice, and all lengths share the global blocked set.
    for ordinal in range(wanted):
        goal=int((ordinal+.5)*max(0,total-target)/wanted)
        choice=nearest_free(preferred_sorted,preferred_starts,goal) or nearest_free(token_candidates,token_starts,goal)
        if choice is None: continue
        selected.append(choice); kinds.append(preferred.get(choice,'token-window'))
        blocked.append(choice); hashes.add(sha(stream[choice[0]:choice[1]]))
    # Fill any missed bins deterministically from remaining free windows.
    if len(selected)<wanted:
        ranked=sorted(preferred_sorted,key=lambda r:(sha(f'more-prose-preferred-v1\0{panel}\0{length}\0{r[0]}\0{r[1]}'),r[0]))
        ranked+=sorted(token_candidates,key=lambda r:(sha(f'more-prose-token-v1\0{panel}\0{length}\0{r[0]}\0{r[1]}'),r[0]))
        for r in ranked:
            if len(selected)>=wanted: break
            if usable(r):
                selected.append(r); kinds.append(preferred.get(r,'token-window')); blocked.append(r); hashes.add(sha(stream[r[0]:r[1]]))
    selected,kinds=zip(*sorted(zip(selected,kinds),key=lambda x:x[0])) if selected else ((),())
    docs=[stream[a:b].decode('utf-8') for a,b in selected]
    return docs,selected,kinds

def check_old_ranges(book,panel,stream,doc_paras):
    existing_docs, ranges=book.make_documents(doc_paras)
    rows=[r for r in read_tsv(BOOKS/'prepared/fragments.tsv') if r['panel']==panel]
    by_len={name:[] for name,_,_ in LENGTHS}
    for row in rows: by_len[row['length']].append((int(row['start_byte']),int(row['end_byte'])))
    for length,_,_ in LENGTHS:
        if sorted(by_len[length])!=sorted(ranges[length]): raise ValueError(f'{panel}/{length}: existing windows do not reproduce')
        pinned=(BOOKS/'prepared/data/external'/f'{panel}-{length}-r24.docs').read_bytes()
        if sha(pinned)!=sha(('\n'.join(existing_docs[length])+'\n').encode()): raise ValueError(f'{panel}/{length}: existing docs do not reproduce')
    return existing_docs,ranges

def proof_case(rules,docs,mapping,book):
    return book.proof_case(rules,docs,mapping)

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--repo',type=Path,default=DEFAULT_REPO)
    ap.add_argument('--out',type=Path,default=ROOT)
    ap.add_argument('--refresh-expected',action='store_true')
    args=ap.parse_args(); repo=args.repo.resolve(); out=args.out.resolve()
    book=load_book_kit()
    norm_path=repo/'matcher_rs/process_map/NORMALIZE.txt'; norm_blob=norm_path.read_bytes()
    mapping=dict(line.split('\t',1) for line in norm_blob.decode().splitlines())
    old_audit={r['panel']:r for r in read_tsv(BOOKS/'prepared/source-audit.tsv')}
    old_fragments=read_tsv(BOOKS/'prepared/fragments.tsv')
    high_refs={r['case']:r for r in read_tsv(BOOKS/'prepared/reference.tsv')}
    low_refs={r['case'].replace('external/vocab-','external/books-'):r for r in read_tsv(VOCAB/'prepared/reference.tsv')}
    dictionary_rows={r['case']:r for r in read_tsv(BOOKS/'prepared/dictionaries.tsv')}
    vocab_dictionary_rows={r['case']:r for r in read_tsv(VOCAB/'prepared/dictionaries.tsv')}
    ext=out/'data/external'; expected=[('panel','cell','units_per_pass','proof')]
    refs=[('case','source_dictionary','source_ref_case','source_docs','source_matching_docs','source_hits','docs','bytes','matching_docs','hits','result_digest','rule_digest','proof','rules_sha256','docs_sha256')]
    fragments=[('panel','length','ordinal','start_byte','end_byte','bytes','sha256','kind')]
    audit=[('panel','ebook','unique_paragraphs','training_paragraphs','reserved_paragraphs','training_sha256','reserved_sha256','reserved_stream_sha256','old_windows','new_short','new_medium','new_long','normalization_sha256')]
    pins=[('kind','id','path','sha256')]
    generated=[]; index=[]; plan_rows={panel:[] for _,_,panel in SPECS}; all_new_hashes=set()
    source_pins={r['id']:r for r in read_tsv(BOOKS/'kit/source-pins.tsv')}
    for lang,ebook,panel in SPECS:
        source=BOOKS/'texts'/f'{ebook}.txt'; blob=source.read_bytes()
        pin=source_pins[ebook]
        if sha(blob)!=pin['sha256']: raise ValueError(f'{panel}: source pin mismatch')
        paras,_=book.read_body(source); cutoff=int(len(paras)*.35); train,doc_paras=paras[:cutoff],paras[cutoff:]
        train_sha=sha('\n'.join(train)); reserved_sha=sha('\n'.join(doc_paras)); stream=' '.join(doc_paras); stream_b=stream.encode()
        old_docs,old_ranges=check_old_ranges(book,panel,stream_b,doc_paras)
        auditrow=old_audit[panel]
        if train_sha!=auditrow['train_sha256'] or reserved_sha!=auditrow['doc_partition_sha256']:
            raise ValueError(f'{panel}: fixed 35/65 partition mismatch')
        blocked=[r for ranges in old_ranges.values() for r in ranges]
        new_by_len={}
        # Reserve short messages and paragraph-sized windows first. Long
        # windows are optional controls when the fixed corpus is too small.
        for length,target,tol in sorted(LENGTHS,key=lambda s:s[1]):
            docs,ranges,kinds=choose_windows(stream_b,doc_paras,target,tol,panel,length,blocked,WANTED)
            if len(docs)==0:
                new_by_len[length]=(docs,ranges,kinds)
                continue
            if any(sha(d) in all_new_hashes for d in docs): raise ValueError(f'{panel}/{length}: duplicate text across new windows')
            all_new_hashes.update(sha(d) for d in docs)
            new_by_len[length]=(docs,ranges,kinds)
            for i,((a,b),doc,kind) in enumerate(zip(ranges,docs,kinds,strict=True)):
                fragments.append((panel,length,i,a,b,b-a,sha(doc),kind))
        # Exact interval-level non-overlap against training is guaranteed by
        # using only reserved paragraphs; verify all new intervals and old ones.
        new_ranges=sorted((int(r[3]),int(r[4])) for r in fragments[1:] if r[0]==panel)
        new_ranges=[r for r in new_ranges if r not in [x for rs in old_ranges.values() for x in rs]]
        if any(new_ranges[i][0]<new_ranges[i-1][1] for i in range(1,len(new_ranges))):
            raise ValueError(f'{panel}: new windows overlap')
        for length,_,_ in LENGTHS:
            docs=new_by_len[length][0]
            if not docs: continue
            for source_kind in ('main','rare'):
              for n in RULE_COUNTS:
                source_case=f'external/{panel}-{length}-r{n}' if source_kind=='main' else f'external/vocab-{lang}-{length}-r{n}'
                source_root=BOOKS/'prepared/data/external' if source_kind=='main' else VOCAB/'prepared/data/external'
                rule_path=source_root/(source_case.split('/')[-1]+'.rules')
                rules=rule_path.read_text(encoding='utf-8').splitlines()
                if len(rules)!=n: raise ValueError(f'{source_case}: wrong rule count')
                digest=sha(rule_path.read_bytes())
                source_ref_key=source_case if source_kind=='main' else source_case.replace('external/vocab-','external/books-')
                source_reference=(high_refs if source_kind=='main' else low_refs)[source_ref_key]
                source_dict=(dictionary_rows if source_kind=='main' else vocab_dictionary_rows)[source_case.split('/')[-1]]
                source_rule_sha=source_dict.get('rules_sha256',source_dict.get('rule_sha256'))
                if digest!=source_rule_sha: raise ValueError(f'{source_case}: source dictionary pin mismatch')
                case_name=f'more-{lang}-{length}-{source_kind}-r{n}'; case='external/'+case_name
                rules_path=ext/(case_name+'.rules'); docs_path=ext/(case_name+'.docs')
                rules_path.parent.mkdir(parents=True,exist_ok=True)
                rules_path.write_bytes(rule_path.read_bytes())
                docs_path.write_bytes(('\n'.join(docs)+'\n').encode())
                generated.extend((rules_path,docs_path)); index.append((case_name,'mixed',len(docs),n))
                stats=proof_case(rules,docs,mapping,book)
                refs.append((case,source_case,source_reference['case'],source_reference['docs'],source_reference['matching_docs'],source_reference['hits'],len(docs),*stats,digest,sha(docs_path.read_bytes())))
                for api in APIS: expected.append((panel,case+'/'+api,len(docs),stats[-1]))
                plan_rows[panel].extend(case+'/'+api for api in APIS)
                pins.append(('dictionary',case_name,str(rule_path),digest))
        pins.append(('book',panel,str(source),sha(blob)))
        pins.append(('partition',panel,str(BOOKS/'prepared/source-audit.tsv'),sha((BOOKS/'prepared/source-audit.tsv').read_bytes())))
        audit.append((panel,ebook,len(paras),len(train),len(doc_paras),train_sha,reserved_sha,sha(stream_b),sum(map(len,old_ranges.values())),len(new_by_len['short'][0]),len(new_by_len['medium'][0]),len(new_by_len['long'][0]),sha(norm_blob)))
    pins.append(('normalization-map','NORMALIZE',str(norm_path),sha(norm_blob)))
    pins.append(('prior-window-ranges','fragments.tsv',str(BOOKS/'prepared/fragments.tsv'),sha((BOOKS/'prepared/fragments.tsv').read_bytes())))
    index_path=ext/'index.tsv'; table(index_path,index); generated.append(index_path)
    for panel,cells in plan_rows.items():
        # Stable SHA ordering prevents source order from becoming a hidden factor.
        ordered=sorted(cells,key=lambda c:sha('more-prose-plan-v1\0'+c))
        path=out/'plans'/f'{panel}.txt'; write_lines(path,ordered); generated.append(path)
    for name,rows in [('reference.tsv',refs),('fragments.tsv',fragments),('source-audit.tsv',audit),('source-pins.tsv',pins)]:
        path=out/name; table(path,rows); generated.append(path)
    exp=out/'expected.tsv'; table(exp,expected); generated.append(exp)
    archived=KIT/'expected.tsv'
    if archived.exists() and archived.read_bytes()!=exp.read_bytes():
        if not args.refresh_expected: raise ValueError('new expected proof table differs from archived kit/expected.tsv')
        archived.write_bytes(exp.read_bytes())
    elif not archived.exists(): archived.write_bytes(exp.read_bytes())
    sums=[f'{sha(p.read_bytes())}  {p.relative_to(out)}' for p in sorted(generated)]
    write_lines(out/'generated.sha256',sums)
    kit_files=sorted(p for p in KIT.iterdir() if p.is_file() and p.name!='manifest.sha256')
    write_lines(KIT/'manifest.sha256',[f'{sha(p.read_bytes())}  {p.name}' for p in kit_files])
    counts_by_panel={r[0]:(r[9],r[10],r[11]) for r in audit[1:]}
    short=min(v[0] for v in counts_by_panel.values()); med=min(v[1] for v in counts_by_panel.values()); long=min(v[2] for v in counts_by_panel.values())
    print(f'Prepared {len(index)} dictionary/window cases / {len(expected)-1} API cells; per-language windows short/medium/long:',sorted(counts_by_panel.items()))
    print(f'Minimum windows in any source-language group: short={short}, medium={med}, long={long}; no timing/build performed.')

if __name__=='__main__': main()
