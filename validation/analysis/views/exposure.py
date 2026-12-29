"""Folded projection exposure in staged mixed expression fixtures, without worker execution."""
import argparse,csv,re,statistics
from collections import Counter,defaultdict
from pathlib import Path

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--scratch',type=Path,default=Path('/workspace/scratch'))
p.add_argument('--repo',type=Path,default=Path(__file__).resolve().parent/'trial')
p.add_argument('--runs',type=Path,default=Path('/workspace/scratch/ongoing/ninth/integration/runs'))
a=p.parse_args()
norm=dict(l.split('\t',1) for l in (a.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().splitlines())
assert all(norm.values()) and all(norm.get(chr(i),chr(i))==chr(i).lower() for i in range(128))
assert not any(re.search('[A-Z]',v) for v in norm.values())
fold=str.maketrans(norm)
roots={'case':'continuum/unstable/novel','langs':'continuum/unstable/language',
       'natural':'rethink/mine/compounds','rules':'horizon/scope-log/ordinary',
       'west':'flow/data','confirm':'flow/confirm-log/work/data','hold':'horizon/hold/data',
       'external':'ongoing/tenth/held/data'}


def folded_keys(rules):
    keys=set()
    for i,r in enumerate(rules):
        for part in re.split('[~&|]',r):
            t=part.removesuffix('{2,}').replace(r'\b','')
            assert t and not any(c in t for c in '{}\\')
            keys.add(t.translate(fold) if i%2 else t)
    keys=[w.translate(fold) for w in keys]
    return (len(keys)>=4 and all(re.search('[a-z]',k) and not re.search('[A-Z]',k) for k in keys)
            and (len(keys)>64 or sum(len(k.encode()) for k in keys)<=512)
            and len({k[0] for k in keys if k[0].isascii()})>=4)


def span_count(edits,n):
    # Ignore empty replacements. The pinned NORMALIZE map is non-erasing.
    first=next((i for i,(_,_,ordinary) in enumerate(edits) if not ordinary),None)
    if first is None:return 0
    prev=0
    spans=0
    for start,end,_ in edits[first:]:
        spans+=1+(start!=prev)
        prev=end
    return spans+(prev!=n)


prefix=[0]*256
for k in norm:
    if not k.isascii():
        b=k.encode()
        prefix[b[0]]|=1<<((b[1]&63)>>3)


def probe_decodes(data,at,key,stride):
    """Count scalar decodes inside changed_suffix given its known first key."""
    n=len(data)
    decodes=0
    if stride and n-at>=128:
        while at+stride<n:
            candidates=[i for i in range(at,at+stride)
                        if prefix[data[i]] & (1<<((data[i+1]&63)>>3))]
            if len(candidates)>stride//8:break
            if key<at+stride:
                assert key in candidates
                decodes+=1+candidates.index(key)
                at=key
                break
            decodes+=len(candidates)
            at+=stride
        while at<n and 128<=data[at]<192:at+=1
    assert at<=key
    while at+8<=n:
        leads=[i for i in range(at,at+8) if data[i]>=192]
        if len(leads)>1:break
        if leads:
            decodes+=1
            if key==leads[0]:return decodes
        at+=8
    return decodes+sum(b<128 or b>=192 for b in data[at:key+1])


def row(doc):
    data=doc.encode()
    c=Counter(rows=1,bytes=len(data),ascii=doc.isascii())
    if doc.isascii():return c
    idx=next((i for i,ch in enumerate(doc) if not ch.isascii() and ch in norm),None)
    if idx is None:return c
    left=len(doc[:idx].encode())
    c['projected']=1
    c['projectedBytes']=len(data)
    c['suffixBytes']=len(data)-left
    c['suffixScalars']=len(doc)-idx
    # The current iterator trims stable trailing 64-byte ASCII blocks.
    # The first non-ASCII key prevents any leading trim.
    end=len(data)
    while end-left>=64:
        tail=data[end-64:end]
        if not tail.isascii() or tail.lower()!=tail:break
        end-=64
    c['oldWalk']=len(doc)-idx-(len(data)-end)
    # Count work outside changed_suffix. A probe may still decode keys or
    # dense non-ASCII text internally, so these counts do not predict time.
    probe=left+1
    looking=False
    seek=0
    changes=[]
    unicode_edits=[]
    assembled=bytearray()
    i=0
    for ch in doc:
        value=norm.get(ch)
        n=len(ch.encode())
        if i>=left:
            if i>=probe and not looking:
                looking=True
                seek=i
                c['probes']+=1
            if looking and not ch.isascii() and value is not None:
                c['vbmi']+=probe_decodes(data,seek,i,64)
                c['portable']+=probe_decodes(data,seek,i,0)
                looking=False
                probe=seek+64
            if not looking:
                c['newWalk']+=1
                c['newLookups']+=not ch.isascii()
        if value is not None and i>=left:
            edit=(i,i+n,len(value)==1 and len(value.encode())==n)
            changes.append(edit)
            if not ch.isascii():
                unicode_edits.append(edit)
        assembled.extend((value if value is not None and not ch.isascii() else ch).encode())
        i+=n
    if looking:
        c['vbmi']+=probe_decodes(data,seek,i,64)
        c['portable']+=probe_decodes(data,seek,i,0)
    assert assembled.lower()==doc.translate(fold).encode()
    c['asciiEdits']=len(changes)-len(unicode_edits)
    c['unicodeEdits']=len(unicode_edits)
    c['unalignedEdits']=sum(not ordinary for _,_,ordinary in unicode_edits)
    c['multiple']=len(unicode_edits)>1
    c['spansOld']=span_count(changes,len(data))
    c['spansNew']=span_count(unicode_edits,len(data))
    c['unaligned']=int(c['spansOld']!=0)
    c['asciiTail']=sum(1 for x in doc[idx:] if x.isascii())
    return c

metrics=defaultdict(Counter)
cells={}
seen={}
for zone,root in roots.items():
    f=a.scratch/root/'external'
    for line in (f/'index.tsv').read_text().splitlines():
        name,kind,nd,nr=line.split('\t')
        if kind!='mixed':continue
        if zone=='external':
            width=name.split('-')[1];family=zone
        else:
            lang,width,suffix=name.split('-',2)
            family='western' if zone in ('west','confirm','hold') else zone
        rules=(f/(name+'.rules')).read_text().splitlines()
        eligible=folded_keys(rules)
        body=(f/(name+'.docs')).read_text()
        if eligible and body not in seen:
            rows=body.rstrip('\n').split('\n')
            assert len(rows)==int(nd)
            base=Counter()
            for t in rows:base.update(row(t))
            seen[body]=base
        stat=seen[body].copy() if eligible else Counter()
        stat['eligible']=int(eligible)
        stat['sets']=1
        metrics[family,width].update(stat)
        if family!='external':
            cells[name]=stat
            metrics['ordinary',width].update(stat)
            metrics['ordinary','all'].update(stat)
            if family=='case' and width=='long':metrics['case-long',lang].update(stat)
columns='sets eligible rows bytes ascii projected projectedBytes suffixBytes suffixScalars asciiTail asciiEdits unicodeEdits multiple unaligned unalignedEdits spansOld spansNew oldWalk probes newWalk newLookups vbmi portable'.split()
print('family','width',*columns)
for label,stat in sorted(metrics.items()):
    print(*label,*(stat[k] for k in columns))

samples=defaultdict(list)
for panel in 'natural-other natural-cjk novel-s novel-hold-s language-s fresh-eval confirm-eval hold-eval rules-eval'.split():
    with (a.runs/f'{panel}-joint9.tsv').open() as fp:
        for r in csv.DictReader(fp,delimiter='\t'):
            suite,name,api=r['cell'].split('/')
            if api not in ('match_ids_into','find_all_into') or r['side']!='1':continue
            samples[name,api].append(int(r['cpu_ns'])/(int(r['passes'])*int(r['units_per_pass'])))
assert len(samples)==774 and len(cells)==387
print('family width cells totalNs eligibleNs anyProjectedNs rowProxyNs bytesProxyNs suffixProxyNs')
for kind in ('case','other','all'):
    for width in ('short','medium','long','all'):
        c=Counter()
        for (name,_),v in samples.items():
            if width!='all' and width!=name.split('-')[1]:continue
            if kind!='all' and (kind=='case')!=('-case' in name):continue
            ns=statistics.median(v)
            c['total']+=ns;c['cells']+=1
            m=cells[name]
            if m['eligible']:
                c['eligible']+=ns
                c['any']+=ns*int(m['projected']>0)
                c['row']+=ns*m['projected']/m['rows']
                c['byte']+=ns*m['projectedBytes']/m['bytes']
                c['suffix']+=ns*m['suffixBytes']/m['bytes']
        print(kind,width,*(round(c[k]) for k in ('cells','total','eligible','any','row','byte','suffix')))

