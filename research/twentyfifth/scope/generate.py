"""Cross existing source terms with the public rule contracts. Output UTF-8, byte exact."""
from pathlib import Path
import hashlib, csv, re, sys
def digest(data):
    return hashlib.sha256(data).hexdigest()
def save(path,items):
    path.write_text(''.join(row+'\n' for row in items))
novel,unseen,out=map(Path,sys.argv[1:])
dst=out/'data/external'
dst.mkdir(parents=True,exist_ok=True)
source=[];editions=[];manifest=[];cross=[];unique={}
for root,kind in [(novel,'novel'),(unseen,'unseen')]:
    for name,family,num,size in csv.reader((root/'index.tsv').open(),delimiter='\t'):
        lang,band,scale=name.split('-')
        assert band in ('short','medium','long')
        docs=(root/(name+'.docs')).read_bytes()
        rules=(root/(name+'.rules')).read_bytes()
        lines=rules.decode().splitlines()
        assert len(lines)==int(size) and len(docs.decode().splitlines())==int(num)
        if kind=='novel':
            assert family=='mixed'
            terms=[re.split('[~|{]',w.replace('\\b',''))[0] for w in lines]
        else:
            assert family=='literal'
            terms=lines
        assert all(t and t.strip()==t and not re.search(r'[&|~{}\\\r\n\t]',t) for t in terms)
        assert len(set(terms))==len(terms)
        book=('\n'.join(terms)+'\n').encode()
        assert unique.setdefault((kind,lang,scale),digest(book))==digest(book)
        source.append('\t'.join((kind,name,digest(rules),digest(docs),digest(book))))
        cross.append('\t'.join((kind,name,lang,band,scale,num,size,str(sum(map(len,docs.splitlines()))))))
        for variant in ['literal','expression','normalize','mixed']:
            label=f'{name}-{variant}'
            editions.append('\t'.join((label,variant,num,size)))
            for suffix,blob in (('docs',docs),('rules',book)):
                filename=f'{label}.{suffix}'
                (dst/filename).write_bytes(blob)
                manifest.append(digest(blob)+'  '+filename)
assert len(cross)==144 and len(unique)==48
save(out/'source.tsv',source)
save(out/'cross.tsv',cross)
save(dst/'index.tsv',editions)
save(out/'generated.sha256',manifest+[digest((dst/'index.tsv').read_bytes())+'  index.tsv'])
print(len(cross),'condition sets',len(editions),'dictionaries',len(unique),'distinct source vocabularies')
