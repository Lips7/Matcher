#!/usr/bin/env python3
"""Build a data-free-pinned UD holdout for stable/leads mixed expressions."""
from __future__ import annotations
import argparse, csv, hashlib, re, struct, unicodedata
from collections import Counter
from pathlib import Path

ROOT=Path(__file__).resolve().parent.parent
KIT=ROOT/'kit'
DEFAULT_INPUTS=Path('/workspace/scratch/rethink/third/inputs')
DEFAULT_REPO=Path('/workspace/Matcher')
SOURCES=(('ar','ar_padt','UD_Arabic-PADT'),('hi','hi_hdtb','UD_Hindi-HDTB'),('he','he_htb','UD_Hebrew-HTB'))
SIZES=(('short',70,42,119),('medium',400,300,500),('long',4096,3604,4587))
COUNTS=(24,128,512)
APIS=('is_match','find','match_ids_into','find_all_into','batch_is_match','batch_find','batch_match_ids','batch_find_all')
PRIOR_ROOTS=(
 Path('/workspace/scratch/rethink/mine/compounds/external'),
 Path('/workspace/scratch/rethink/third/data/external'),
 Path('/workspace/scratch/continuum/unstable/novel/external'),
 Path('/workspace/scratch/continuum/unstable/language/external'),
 Path('/workspace/scratch/continuum/unstable/port/data/external'),
 Path('/workspace/scratch/flow/data/external'),
 Path('/workspace/scratch/horizon/hold/data/external'),
 Path('/workspace/scratch/ongoing/fifth'),
 Path('/workspace/scratch/ongoing/sixth'),
 Path('/workspace/scratch/ongoing/seventh'),
)
SEED=0xcbf29ce484222325

def sha(x):
    if isinstance(x,str): x=x.encode('utf-8')
    return hashlib.sha256(x).hexdigest()
def rank(seed,*fields): return sha(seed+'\0'+'\0'.join(map(str,fields)))
def fold(h,b):
    for x in b: h=((h^x)*0x100000001b3)&0xffffffffffffffff
    return h
def u64(n): return struct.pack('<Q',n)
def table(p,rows):
    p.parent.mkdir(parents=True,exist_ok=True)
    with p.open('w',encoding='utf-8',newline='') as f: csv.writer(f,delimiter='\t',lineterminator='\n').writerows(rows)
def lines(p,values):
    p.parent.mkdir(parents=True,exist_ok=True); p.write_bytes(('\n'.join(values)+'\n').encode())
def read_tsv(p):
    with p.open(encoding='utf-8',newline='') as f:return list(csv.DictReader(f,delimiter='\t'))

def read_conllu(path):
    rows=[]; sid=''; text=''
    for line in path.read_text(encoding='utf-8').splitlines()+['']:
        if line.startswith('# sent_id = '): sid=line[12:].strip()
        elif line.startswith('# text = '): text=' '.join(line[9:].split())
        elif not line:
            if sid and text: rows.append((sid,text))
            sid=text=''
    return rows

def prior_doc_files():
    prefixes=tuple(lang+'-' for lang,_,_ in SOURCES)
    return sorted({p for root in PRIOR_ROOTS if root.exists() for p in root.rglob('*.docs') if p.name.startswith(prefixes)})

def freeze_exclusions(inputs, norm_path):
    prior=prior_doc_files(); prior_pins=[('path','sha256')]
    hay_by_lang={code:[] for code,_,_ in SOURCES}
    for p in prior:
        blob=p.read_bytes(); prior_pins.append((str(p),sha(blob)))
        # The old fixture rows are UTF-8, one document per line.
        try: docs=blob.decode('utf-8').splitlines()
        except UnicodeDecodeError: continue
        stem=p.name
        for lang,_,_ in SOURCES:
            if stem.startswith(lang+'-'):
                hay_by_lang[lang].extend(docs)
    hay_by_lang={lang:'\n'.join(docs) for lang,docs in hay_by_lang.items()}
    exclusions=[('source','sent_id','text_sha256','reason')]
    for lang,base,_ in SOURCES:
        source=inputs/(base+'-ud-test.conllu')
        for sid,text in read_conllu(source):
            if text in hay_by_lang[lang]:
                exclusions.append((lang,sid,sha(text),'exact sentence occurs in prior generated .docs'))
    table(KIT/'exclusions.tsv',exclusions)
    table(KIT/'prior-doc-pins.tsv',prior_pins)
    return len(prior),len(exclusions)-1

def stable_words(path,mapping):
    tf=Counter()
    for line in path.read_text(encoding='utf-8').splitlines():
        if not line[:1].isdigit():continue
        cols=line.split('\t'); word=cols[1]
        if 2<=len(word)<=12 and not word.isascii() and all(unicodedata.category(c)[0] in 'LM' for c in word):
            if all(c not in mapping for c in word):tf[word]+=1
    ordered=sorted(tf,key=lambda w:(-tf[w],sha('label-held-frequency-v1\0'+w)))
    rare=sorted((w for w,n in tf.items() if n==1),key=lambda w:rank('label-held-singleton-v1',w))
    if len(ordered)<max(COUNTS) or len(rare)<max(COUNTS):raise ValueError(f'{path}: insufficient stable common/singleton words')
    return tf,ordered,rare

def record_inputs(inputs):
    rows=[('kind','id','local_path','upstream_url','sha256','bytes')]
    for lang,base,treebank in SOURCES:
        for split in ('train','test'):
            p=inputs/f'{base}-ud-{split}.conllu'; blob=p.read_bytes()
            url=f'https://raw.githubusercontent.com/UniversalDependencies/{treebank}/r2.16/{p.name}'
            rows.append(('ud-'+split,f'{lang}-{split}',str(p),url,sha(blob),len(blob)))
    return rows

def make_rules(words,n):
    out=[]
    # Every line is joint; every rule has two different stable terms. Half
    # are positive conjunctions, half contain an explicit veto. Scope alternates.
    for i in range(n):
        a=words[i]; b=words[(i+7)%n]
        if a==b:raise ValueError('term pair collision')
        guard=(i%4 in (0,3))
        op='&' if i%4 in (0,1) else '~'
        left=(r'\b'+a+r'\b') if guard else a
        out.append(left+op+b)
    return out

def overlap(a,b):return a[0]<b[1] and b[0]<a[1]

def select_docs(lang,rows,excluded):
    # Deduplicate exact text and block every sentence previously present in a
    # generated corpus. Runs are then source-adjacent test records only.
    clean=[]; seen=set()
    for index,(sid,text) in enumerate(rows):
        digest=sha(text)
        if digest in excluded or digest in seen:continue
        seen.add(digest); clean.append((index,sid,text,digest))
    runs=[];cur=[];last=None
    for row in clean:
        if last is not None and row[0]!=last+1:
            if cur:runs.append(cur)
            cur=[]
        cur.append(row);last=row[0]
    if cur:runs.append(cur)
    selected=[]; used=set()
    # Long groups have priority. Each group is a consecutive source run and
    # no constituent sentence can occur in any other selected length.
    long_cands=[]
    for run in runs:
        buf=[]; n=0
        for row in run:
            add=len(row[2].encode())+(1 if buf else 0)
            buf.append(row);n+=add
            if n>=4096:
                if n<=4587:long_cands.append((buf[:],n))
                buf=[];n=0
    for group,n in sorted(long_cands,key=lambda item:rank('label-held-long-v1',lang,item[0][0][1],item[0][-1][1])):
        ids={r[1] for r in group}
        if ids&used:continue
        doc=' '.join(r[2] for r in group)
        selected.append(('long',doc,group,n));used|=ids
    # Medium is chosen from remaining adjacent source records, then short.
    remaining=[r for r in clean if r[1] not in used]
    def contiguous_runs(records):
        out=[];cur=[];last=None
        for row in records:
            if last is not None and row[0]!=last+1:
                if cur:out.append(cur)
                cur=[]
            cur.append(row);last=row[0]
        if cur:out.append(cur)
        return out
    medium_cands=[]
    for run in contiguous_runs(remaining):
        for i in range(len(run)):
            total=0
            for j in range(i,min(len(run),i+8)):
                total+=len(run[j][2].encode())+(1 if j>i else 0)
                if 300<=total<=500:medium_cands.append((run[i:j+1],total))
                if total>500:break
    for group,n in sorted(medium_cands,key=lambda item:rank('label-held-medium-v1',lang,item[0][0][1],item[0][-1][1])):
        ids={r[1] for r in group}
        if ids&used:continue
        selected.append(('medium',' '.join(r[2] for r in group),group,n));used|=ids
        if sum(s[0]=='medium' for s in selected)>=24:break
    # Short fragments use one still-unallocated original test sentence each.
    short_cands=[]
    for row in clean:
        if row[1] in used:continue
        text=row[2]; chars=[]; pos=0
        bounds=[]; bytepos=0
        for word in re.finditer(r'\S+',text):
            a=len(text[:word.start()].encode());z=len(text[:word.end()].encode())
            bounds.append((a,z,word.start(),word.end()))
        for i,(a,_,char_start,_) in enumerate(bounds):
            for j in range(i,len(bounds)):
                _,z,_,char_end=bounds[j]; size=z-a
                if size>119:break
                if size>=42:
                    frag=text[char_start:char_end]
                    short_cands.append((row,frag,a,z,size))
        if 42<=len(text.encode())<=119:short_cands.append((row,text,0,len(text.encode()),len(text.encode())))
    chosen=set()
    for row,frag,start,end,n in sorted(short_cands,key=lambda x:rank('label-held-short-v1',lang,x[0][1],x[2],x[3])):
        if row[1] in used or row[1] in chosen:continue
        selected.append(('short',frag,[row],n));chosen.add(row[1])
        if len(chosen)>=24:break
    # Stable per-length ordinal order after selection.
    out=[]
    for length,_,_,_ in SIZES:
        group=sorted((x for x in selected if x[0]==length),key=lambda x:(x[2][0][0],x[2][-1][0]))
        out.extend((length,x) for x in group)
    return out,clean

def view(doc,mapping):
    out=[]; spans=[]; pos=0
    for ch in doc:
        end=pos+len(ch.encode()); val=mapping.get(ch,ch)
        if not val:raise ValueError('empty normalization output')
        out.append(val);spans.extend([(pos,end)]*len(val));pos=end
    return ''.join(out),spans
def first(v,word,guard=False):
    text,spans=v
    def wc(i):return 0<=i<len(text) and (text[i]=='_' or text[i].isalnum())
    i=text.find(word)
    while i>=0:
        j=i+len(word)
        if not guard or not (wc(i-1) or wc(j)):return spans[i][0],spans[j-1][1]
        i=text.find(word,i+1)
    return None
def check_case(rules,docs,mapping):
    parsed=[]
    for i,line in enumerate(rules):
        m=re.fullmatch(r'(\\b)?([^\\&~]+?)(\\b)?([&~])([^\\]+)',line)
        if not m:raise ValueError(f'unsupported expression: {line!r}')
        pre,a,post,op,b=m.groups(); guard=bool(pre and post)
        is_term=lambda w:bool(w) and all(unicodedata.category(c)[0] in 'LM' for c in w)
        if bool(pre)!=bool(post) or not is_term(a) or not is_term(b) or a==b:raise ValueError(f'bad rule {line!r}')
        normalized=i%2==1; raw=line.encode()
        parsed.append((a,guard,op,b,normalized,struct.pack('<HBQ',4 if normalized else 0,1,len(raw))+raw))
    d=fold(SEED,u64(len(rules)))
    for i,item in enumerate(parsed):d=fold(d,struct.pack('<I',i)+item[-1])
    h=SEED; total=hits=matching=0
    for doc in docs:
        b=doc.encode();total+=len(b);h=fold(h,u64(len(b))+b)
        raw_view=('',[])
        norm_view=view(doc,mapping); raw_view=view(doc,{})
        found=[]
        for rid,(a,g,op,bword,normalized,meta) in enumerate(parsed):
            text=norm_view if normalized else raw_view
            x=first(text,a,g);y=first(text,bword)
            if x is None:continue
            if op=='&':
                if y is None:continue
                span=min(x[0],y[0]),max(x[1],y[1])
            else:
                if y is not None:continue
                span=x
            found.append(struct.pack('<IQQ',rid,*span)+meta)
        matching+=bool(found);hits+=len(found);h=fold(h,u64(len(found))+b''.join(found))
    return total,matching,hits,f'{h:016x}',f'{d:016x}',f'{fold(d,u64(h)):016x}'

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--inputs',type=Path,default=DEFAULT_INPUTS)
    ap.add_argument('--repo',type=Path,default=DEFAULT_REPO)
    ap.add_argument('--out',type=Path,default=ROOT)
    ap.add_argument('--freeze-exclusions',action='store_true')
    ap.add_argument('--freeze-sources',action='store_true')
    ap.add_argument('--refresh-expected',action='store_true')
    args=ap.parse_args(); inputs=args.inputs.resolve(); repo=args.repo.resolve(); out=args.out.resolve()
    norm_path=repo/'matcher_rs/process_map/NORMALIZE.txt'; norm_blob=norm_path.read_bytes()
    mapping=dict(line.split('\t',1) for line in norm_blob.decode().splitlines())
    if args.freeze_exclusions:
        nf,ne=freeze_exclusions(inputs,norm_path);print(f'froze {ne} sentence exclusions from {nf} prior docs')
    input_rows=record_inputs(inputs)
    input_rows.append(('normalization-map','NORMALIZE',str(norm_path),'local Matcher map',sha(norm_blob),len(norm_blob)))
    if args.freeze_sources or not (KIT/'source-pins.tsv').exists():
        table(KIT/'source-pins.tsv',input_rows)
    elif read_tsv(KIT/'source-pins.tsv') != [{k:str(v) for k,v in zip(('kind','id','local_path','upstream_url','sha256','bytes'),r)} for r in input_rows[1:]]:
        raise ValueError('source files or normalization map differ from frozen source-pins.tsv')
    if not (KIT/'exclusions.tsv').exists():raise ValueError('missing frozen exclusions.tsv; run --freeze-exclusions once')
    exclusion_rows=read_tsv(KIT/'exclusions.tsv')
    exclude_keys={lang:set() for lang,_,_ in SOURCES}
    source_records={lang:{sid:sha(text) for sid,text in read_conllu(inputs/(base+'-ud-test.conllu'))} for lang,base,_ in SOURCES}
    for row in exclusion_rows:
        if row['sent_id'] not in source_records[row['source']] or source_records[row['source']][row['sent_id']]!=row['text_sha256']:
            raise ValueError(f'frozen exclusion no longer matches its test sentence: {row["source"]}/{row["sent_id"]}')
        exclude_keys[row['source']].add(row['text_sha256'])
    data=out/'data/external'; index=[('case','family','docs','rules')]
    expected=[('panel','cell','units_per_pass','proof')]
    reference=[('case','docs','bytes','matching_docs','hits','result_digest','rule_digest','proof','rules_sha256','docs_sha256')]
    dictionaries=[('case','source','frequency_band','rules','stable_terms','frequency_min','frequency_median','frequency_max','distinct_leads','branch_predicate','all_rules_joint','guarded_rules','and_rules','veto_rules','rules_sha256')]
    branch_audit=[('case','source','stable_nonascii_terms','normalization_key_terms','distinct_leads','max_term_fanout','raw_scope_rules','normalized_scope_rules','joint_rules','guarded_rules','and_rules','veto_rules','static_eligibility','runtime_uncertainty')]
    selections=[('case','source','length','ordinal','bytes','sha256','selection_kind','first_sent_id','last_sent_id')]
    members=[('case','ordinal','source','sent_id','text_sha256','source_record_index')]
    impacts=[('case','docs','bytes','changed_docs','changed_scalars','source_scalars','changed_bytes_delta','changed_doc_rate','changed_scalar_rate')]
    all_generated=[]; plan_by_source={}; audit=[('source','train_rows','test_rows','excluded_rows','remaining_unique_sentences','long_docs','medium_docs','short_docs','status','train_sha256','test_sha256')]
    for lang,base,treebank in SOURCES:
        train_path=inputs/(base+'-ud-train.conllu');test_path=inputs/(base+'-ud-test.conllu')
        train=read_conllu(train_path);test=read_conllu(test_path)
        tf,common,rare=stable_words(train_path,mapping)
        selected,remaining=select_docs(lang,test,exclude_keys.get(lang,set()))
        long_n=sum(k=='long' for k,_ in selected);medium_n=sum(k=='medium' for k,_ in selected);short_n=sum(k=='short' for k,_ in selected)
        status='included' if long_n>=8 else 'excluded: fewer than 8 untouched long groups'
        audit.append((lang,len(train),len(test),len(exclude_keys.get(lang,set())),len(remaining),long_n,medium_n,short_n,status,sha(train_path.read_bytes()),sha(test_path.read_bytes())))
        if long_n<8:continue
        grouped={k:[] for k,_,_,_ in SIZES}
        for length,entry in selected:grouped[length].append(entry)
        plan_by_source[lang]=[]
        for length,_,_,_ in SIZES:
            docs=[entry[1] for entry in grouped[length]]
            if not docs:continue
            for band,pool in (('common',common),('singleton',rare)):
                for n in COUNTS:
                    words=pool[:n]
                    rules=make_rules(words,n)
                    case=f'label-held-{lang}-{length}-{band}-r{n}'
                    rpath=data/(case+'.rules');dpath=data/(case+'.docs')
                    lines(rpath,rules);lines(dpath,docs);all_generated.extend((rpath,dpath))
                    index.append((case,'mixed',len(docs),n))
                    stats=check_case(rules,docs,mapping)
                    reference.append(('external/'+case,len(docs),*stats,sha(rpath.read_bytes()),sha(dpath.read_bytes())))
                    for api in APIS:expected.append(('label-held-'+lang,'external/'+case+'/'+api,len(docs),stats[-1]))
                    plan_by_source[lang].extend('external/'+case+'/'+api for api in APIS)
                    items=grouped[length]
                    for ordinal,entry in enumerate(items):
                        kind,doc,group,nbytes=entry
                        firstrow,lastrow=group[0],group[-1]
                        selections.append(('external/'+case,lang,length,ordinal,nbytes,sha(doc),kind,firstrow[1],lastrow[1]))
                        for rec in group:members.append(('external/'+case,ordinal,lang,rec[1],rec[3],rec[0]))
                    data_rules=words
                    vals=[tf[w] for w in data_rules]
                    leads=sorted({w.encode('utf8')[0] for w in data_rules})
                    guarded=sum(i%2==0 for i in range(n));andc=sum(i%4 in (0,1) for i in range(n));vetoc=n-andc
                    dictionaries.append(('external/'+case,lang,band,n,n,min(vals),sorted(vals)[len(vals)//2],max(vals),len(leads),'stable && index=leads && lead_count<=3 && mixed_scope',1,guarded,andc,vetoc,sha(rpath.read_bytes())))
                    fan=Counter()
                    for i,w in enumerate(words):fan[w]+=1;fan[words[(i+7)%n]]+=1
                    branch_audit.append(('external/'+case,lang,1,0,len(leads),max(fan.values()),n//2,n//2,n,guarded,andc,vetoc,'stable/leads static predicates pass','No compiled route or runtime activation claim; dispatch may depend on build and input evidence.'))
                    changed_docs=changed_scalars=source_scalars=delta=0
                    for doc in docs:
                        transformed=''.join(mapping.get(c,c) for c in doc)
                        changed_docs+=transformed!=doc
                        for c in doc:
                            source_scalars+=1
                            if mapping.get(c,c)!=c:
                                changed_scalars+=1;delta+=len(mapping[c].encode())-len(c.encode())
                    impacts.append(('external/'+case,len(docs),sum(len(d.encode()) for d in docs),changed_docs,changed_scalars,source_scalars,delta,changed_docs/max(1,len(docs)),changed_scalars/max(1,source_scalars)))
    if len(index)<=1:raise ValueError('no sources passed the frozen minimum-long-doc gate')
    table(data/'index.tsv',index[1:]);all_generated.append(data/'index.tsv')
    exp_path=out/'expected.tsv';table(exp_path,expected)
    archived=KIT/'expected.tsv'
    if archived.exists() and archived.read_bytes()!=exp_path.read_bytes():
        if not args.refresh_expected:raise ValueError('expected proof differs from archived kit/expected.tsv')
        archived.write_bytes(exp_path.read_bytes())
    elif not archived.exists():archived.write_bytes(exp_path.read_bytes())
    table(out/'reference.tsv',reference);table(out/'dictionaries.tsv',dictionaries);table(out/'branch-audit.tsv',branch_audit)
    table(out/'selected.tsv',selections);table(out/'members.tsv',members);table(out/'impact.tsv',impacts);table(out/'source-audit.tsv',audit)
    plan_files=[]
    for lang,cells in plan_by_source.items():
        p=out/'plans'/f'label-held-{lang}.txt';lines(p,sorted(cells,key=lambda c:rank('label-held-plan-v1',c)));plan_files.append(p)
    generated=all_generated+[out/x for x in ('expected.tsv','reference.tsv','dictionaries.tsv','branch-audit.tsv','selected.tsv','members.tsv','impact.tsv','source-audit.tsv','kit/source-pins.tsv','kit/exclusions.tsv','kit/prior-doc-pins.tsv')]+plan_files
    lines(out/'generated.sha256',(f'{sha(p.read_bytes())}  {p.relative_to(out)}' for p in sorted(set(generated))))
    print('cases',len(index)-1,'cells',len(expected)-1,'source summary',[(r[0],r[5],r[6],r[7]) for r in audit[1:]])
if __name__=='__main__':main()
