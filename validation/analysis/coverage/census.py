#!/usr/bin/env python3
"""Offline prefix-candidate census; outputs hashes/metrics, never document text."""
from __future__ import annotations
import csv, hashlib, re
from collections import Counter, defaultdict
from pathlib import Path

SCRATCH=Path('/workspace/scratch')
OUT=Path(__file__).resolve().parent
REPO=Path('/workspace/Matcher')
NORM=REPO/'matcher_rs/process_map/NORMALIZE.txt'
PLANS={k:SCRATCH/f'ongoing/eleventh/{k}/plans' for k in ('probe','exposure','reading','vocab')}
STRIDES={'vbmi64':64,'avx2_32':32,'neon16':16}

norm={}
for line in NORM.read_text(encoding='utf-8').splitlines():
    if not line: continue
    key,val=line.split('\t',1)
    norm[key]=val
MASK_KEYS={
 'nonascii_normalize_key':{c for c in norm if not c.isascii()},
 'nonascii_fold':{c for c,v in norm.items() if not c.isascii() and not v.isascii()},
 'normalize':set(norm),
}
MASK_PREFIX={}
for mask,keys in MASK_KEYS.items():
    table=[0]*256
    for c in keys:
        b=c.encode('utf-8')
        table[b[0]] |= 255 if c.isascii() else 1 << ((b[1]&63)>>3)
    MASK_PREFIX[mask]=table

def decode_at(data,i):
    b=data[i]
    width=1 if b<0x80 else 2 if b<0xe0 else 3 if b<0xf0 else 4
    return data[i:i+width].decode('utf-8')

def exact_key(data,i,keys):
    try: c=decode_at(data,i)
    except UnicodeDecodeError: return False
    return bool(c and c in keys)

def length_class(name):
    m=re.search(r'-(short|medium|long)-',name)
    return m.group(1) if m else 'unlabeled'

def language(name):
    # The first component is ISO-like language for prose panels; held/context
    # fixtures are explicitly labeled as a family rather than inferred.
    first=name.split('-',1)[0]
    return first if re.fullmatch(r'[a-z]{2,3}',first) else 'mixed'

def scan_simd(data,stride,mask):
    n=len(data); base=0; blocks=0; cand=0; verified=0; dense=None
    threshold=stride//8
    table=MASK_PREFIX[mask]; keys=MASK_KEYS[mask]
    while base+stride<n: # scanner's actual block is stride+1 bytes
        blocks += 1
        starts=[i for i in range(base,base+stride) if i+1<n and table[data[i]] & (1 << ((data[i+1]&63)>>3))]
        if len(starts)>threshold:
            dense=base
            break
        cand += len(starts)
        found=False
        for i in starts:
            verified += 1
            if exact_key(data,i,keys):
                return {'status':'vector_hit','base':base,'blocks':blocks,'candidates':cand,
                        'verified':verified,'dense':None,'key':i,'scalar_chars':0}
        base += stride
    # On dense block / exhausted vector scan, the scalar walk starts at base
    # after rounding to a UTF-8 boundary, as in scan().
    while base<n and data[base]&0xc0==0x80: base+=1
    s=base; chars=0
    while s<n:
        # Valid UTF-8 fixture. Decode one scalar at the current boundary.
        ch=decode_at(data,s)
        chars+=1
        if ch in keys:
            return {'status':'dense_fallback' if dense is not None else 'scalar_tail',
                    'base':base,'blocks':blocks,'candidates':cand,'verified':verified,
                    'dense':dense,'key':s,'scalar_chars':chars}
        s+=len(ch.encode('utf-8'))
    return {'status':'no_key','base':base,'blocks':blocks,'candidates':cand,'verified':verified,
            'dense':dense,'key':None,'scalar_chars':chars}

def scalar_scan(data,keys,generic=False):
    # Model changed_suffix's generic 8-byte lead-byte loop, then its ordered
    # char iterator. Counts are operations, not cycles.
    if generic:
        pos=0; chars=0
        while pos<len(data):
            ch=decode_at(data,pos); chars+=1
            if ch in keys:
                return {'status':'scalar_hit','word_chunks':0,'lead_checks':0,'tail_chars':chars,'key':pos,'fallback':None}
            pos+=len(ch.encode('utf-8'))
        return {'status':'no_key','word_chunks':0,'lead_checks':0,'tail_chars':chars,'key':None,'fallback':None}
    n=len(data); off=0; words=0; lead_checks=0; chars=0; fallback=None
    while off+8<=n:
        word=data[off:off+8]
        leads=[j for j,b in enumerate(word) if b>=0xc0]
        words+=1
        if len(leads)>1:
            fallback=off; break
        if leads:
            lead_checks+=1
            i=off+leads[0]
            ch=decode_at(data,i)
            if ch in keys:
                return {'status':'scalar_hit','word_chunks':words,'lead_checks':lead_checks,
                        'tail_chars':0,'key':i,'fallback':None}
        off+=8
    while off<n and data[off]&0xc0==0x80: off+=1
    pos=off
    while pos<n:
        ch=decode_at(data,pos); chars+=1
        if ch in keys:
            return {'status':'scalar_tail','word_chunks':words,'lead_checks':lead_checks,
                    'tail_chars':chars,'key':pos,'fallback':fallback}
        pos+=len(ch.encode('utf-8'))
    return {'status':'no_key','word_chunks':words,'lead_checks':lead_checks,
            'tail_chars':chars,'key':None,'fallback':fallback}

def root_for(panel,plan):
    if panel=='probe':
        family=next((k for k in ('held','novel','natural','rules','language','unseen') if plan.startswith(k)),None)
        return {'held':SCRATCH/'ongoing/tenth/held/data','novel':SCRATCH/'continuum/unstable/novel',
                'natural':SCRATCH/'rethink/mine/compounds','rules':SCRATCH/'horizon/scope-log/ordinary',
                'language':SCRATCH/'continuum/unstable/language','unseen':SCRATCH/'continuum/main/unseen/data'}.get(family)
    if panel=='exposure':
        for prefix,path in (('context','ongoing/seventh/context/data'),('shift','ongoing/sixth/shift/data'),
                            ('fresh','flow/data'),('confirm','flow/confirm-log/work/data'),
                            ('hold','horizon/hold/data'),('rules','horizon/scope-log/ordinary')):
            if plan.startswith(prefix): return SCRATCH/path
    if panel=='reading' and plan.startswith('books'): return SCRATCH/'ongoing/eleventh/books/fixed/data'
    if panel=='vocab' and plan.startswith('vocab'): return SCRATCH/'ongoing/twelfth/vocabulary/prepared/data'
    return None

def main():
    datasets=[]
    for panel,plandir in PLANS.items():
        ids=set()
        for pf in sorted(plandir.glob('*.txt')):
            for row in pf.read_text(encoding='utf-8').splitlines():
                parts=row.split('/')
                if len(parts)>=3 and parts[0]=='external':
                    root=root_for(panel,pf.stem)
                    if root is None: raise ValueError(f'unmapped {panel}/{pf.stem}/{parts[1]}')
                    ids.add((root,parts[1]))
        for root,name in sorted(ids,key=lambda x:(str(x[0]),x[1])):
            docs=root/'external'/f'{name}.docs'
            if not docs.is_file(): raise FileNotFoundError((panel,name,docs))
            datasets.append((panel,name,docs))
    rows=[]; agg=defaultdict(Counter); agg_hashes=defaultdict(set); seen=set(); simd_cache={}; scalar_cache={}
    for panel,name,docpath in datasets:
        payload=docpath.read_bytes(); ds_hash=hashlib.sha256(payload).hexdigest()
        lines=payload.decode('utf-8').splitlines()
        lang=language(name); size=length_class(name)
        for ix,text in enumerate(lines):
            data=text.encode('utf-8'); n=len(data)
            record={'panel':panel,'dataset':name,'doc':ix,'doc_sha256':hashlib.sha256(data).hexdigest(),
                    'bytes':n,'language':lang,'size':size,'input_nonascii':int(not text.isascii()),
                    'dataset_sha256':ds_hash}
            outcomes={}
            for mask,keys in MASK_KEYS.items():
                target=next((i for i,ch in enumerate(text) if ch in keys),None)
                eligible=not text.isascii()
                first=-1 if target is None else len(text[:target].encode())
                record[mask+'_key_present']=int(target is not None)
                record[mask+'_first_key_byte']=first
                skey=(record['doc_sha256'],mask)
                if eligible:
                    if skey not in scalar_cache: scalar_cache[skey]=scalar_scan(data,keys,generic=(mask=='normalize'))
                    sr=scalar_cache[skey]
                else: sr={'status':'not_activated','word_chunks':0,'lead_checks':0,'tail_chars':0}
                record[mask+'_scalar_status']=sr['status']; record[mask+'_scalar_words']=sr['word_chunks'];record[mask+'_scalar_checks']=sr['lead_checks'];record[mask+'_scalar_chars']=sr['tail_chars']
                outcomes[mask]={}
                for label,stride in STRIDES.items():
                    if not eligible: r={'status':'ascii_not_applicable','blocks':0,'candidates':0,'verified':0,'dense':None,'scalar_chars':0}
                    elif n<128: r={'status':'below_128','blocks':0,'candidates':0,'verified':0,'dense':None,'scalar_chars':0}
                    else:
                        ckey=(record['doc_sha256'],mask,stride)
                        if ckey not in simd_cache: simd_cache[ckey]=scan_simd(data,stride,mask)
                        r=simd_cache[ckey]
                    outcomes[mask][label]=r
                    key=f'{mask}_{label}'
                    record[key+'_status']=r['status'];record[key+'_blocks']=r['blocks'];record[key+'_candidates']=r['candidates'];record[key+'_verified']=r['verified'];record[key+'_scalar_chars']=r['scalar_chars'];record[key+'_dense_byte']=r['dense'] if r['dense'] is not None else -1
            # Deduplicate text globally for independence accounting, but retain
            # every dataset-row observation so panel exposure is visible.
            dh=record['doc_sha256']; independent=dh not in seen; seen.add(dh); record['independent_text']=int(independent)
            rows.append(record)
            for k in ('all','panel:'+panel,'lang:'+lang,'size:'+size,panel+':'+lang,panel+':'+size):
                c=agg[k]; c['rows']+=1; c['bytes']+=n; c['nonascii']+=not text.isascii(); c['long_nonascii']+=not text.isascii() and n>=128
                agg_hashes[k].add(dh)
                for mask,keys in MASK_KEYS.items():
                    key_present=any(ch in keys for ch in text)
                    c[mask+'_key_present']+=key_present
                    c[mask+'_no_key_nonascii']+=not text.isascii() and not key_present
                    c[mask+'_scalar_active']+=not text.isascii()
                    c[mask+'_scalar_words']+=record[mask+'_scalar_words']; c[mask+'_scalar_checks']+=record[mask+'_scalar_checks']; c[mask+'_scalar_chars']+=record[mask+'_scalar_chars']
                    for label,_ in STRIDES.items():
                        item=outcomes[mask][label]; pref=mask+'_'+label
                        c[pref+'_active']+=not text.isascii() and n>=128
                        c[pref+'_dense']+=item['dense'] is not None
                        c[pref+'_vector_hit']+=item['status']=='vector_hit'
                        c[pref+'_no_key']+=item['status']=='no_key'
                        c[pref+'_dense_no_key']+=item['dense'] is not None and item['status']=='no_key'
                        c[pref+'_dense_with_key']+=item['dense'] is not None and item['status']!='no_key'
                        c[pref+'_blocks']+=item['blocks']; c[pref+'_candidates']+=item['candidates']; c[pref+'_verified']+=item['verified']; c[pref+'_scalar_chars']+=item['scalar_chars']
    cols=list(rows[0])
    with (OUT/'documents.tsv').open('w',newline='',encoding='utf-8') as f:
        w=csv.DictWriter(f,fieldnames=cols,delimiter='\t',lineterminator='\n');w.writeheader();w.writerows(rows)
    fixed=['rows','unique_text_hashes','bytes','nonascii','long_nonascii']
    for k,c in agg.items(): c['unique_text_hashes']=len(agg_hashes[k])
    fields=sorted({x for c in agg.values() for x in c if x not in fixed})
    with (OUT/'summary.tsv').open('w',newline='',encoding='utf-8') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(['group',*fixed,*fields]);
        for group,c in sorted(agg.items()): w.writerow([group,*[c[x] for x in fixed],*[c[x] for x in fields]])
    statuses=defaultdict(set); status_rows=Counter(); potential=Counter()
    for row in rows:
        if not row['input_nonascii'] or row['bytes']<128: continue
        scopes=('all','panel:'+row['panel'],'lang:'+row['language'],'size:'+row['size'],
                row['panel']+':'+row['language'],row['panel']+':'+row['size'],
                'dataset:'+row['panel']+'/'+row['dataset'])
        for group in scopes:
            potential[group]+=1
            for mask in MASK_KEYS:
                for width in STRIDES:
                    stem=mask+'_'+width
                    status=row[stem+'_status']
                    dense=row[stem+'_dense_byte']>=0
                    dh=row['doc_sha256']
                    if dense:
                        statuses[(group,mask,width,'dense')].add(dh); status_rows[(group,mask,width,'dense')]+=1
                        if status=='no_key':
                            statuses[(group,mask,width,'dense_no_key')].add(dh); status_rows[(group,mask,width,'dense_no_key')]+=1
                    if status=='vector_hit':
                        statuses[(group,mask,width,'vector_hit')].add(dh); status_rows[(group,mask,width,'vector_hit')]+=1
                    if status=='no_key':
                        statuses[(group,mask,width,'no_key')].add(dh); status_rows[(group,mask,width,'no_key')]+=1
    with (OUT/'fallbacks.tsv').open('w',newline='',encoding='utf-8') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n')
        w.writerow(['group','mask','width','long_nonascii_rows','dense_rows','dense_unique_texts','dense_no_key_rows','dense_no_key_unique_texts','vector_hit_rows','vector_hit_unique_texts','no_key_rows','no_key_unique_texts'])
        keys=sorted({(g,m,sw) for g,m,sw,_ in statuses})
        for g,m,sw in keys:
            get=lambda metric:status_rows[(g,m,sw,metric)]
            uniq=lambda metric:len(statuses[(g,m,sw,metric)])
            w.writerow([g,m,sw,potential[g],get('dense'),uniq('dense'),get('dense_no_key'),uniq('dense_no_key'),get('vector_hit'),uniq('vector_hit'),get('no_key'),uniq('no_key')])
    print(f'{len(datasets)} datasets; {len(rows)} document rows; {len(seen)} unique document texts; wrote hashes/metrics only')
if __name__=='__main__': main()
