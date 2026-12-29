from pathlib import Path
import random, hashlib
d=Path(__file__).resolve().parent
s=Path('/workspace/scratch')
out=d/'data/external';out.mkdir(parents=True,exist_ok=True)
index=[]; manifest=[]; cases=[]; controls=[]
def write(name,data):
 (out/name).write_bytes(data);manifest.append(hashlib.sha256(data).hexdigest()+'  '+name)
for lang in 'de en es it nl fr pt ro sv'.split():
 base=(s/'flow' if lang in ('de','en','es') else s/'flow/confirm-log/work' if lang in ('fr','nl','it') else s/'horizon/hold')/'data/external'
 words=list(dict.fromkeys(w.lower() for w in (base/f'{lang}-short-large.rules').read_text().splitlines() if w.isascii() and w.isalpha()))
 assert len(words)>1024,(lang,len(words))
 for band,offset,size in [('common',0,48),('middle',288,128),('rare',len(words)-512,256)]:
  terms=words[offset:offset+size]
  denied=words[-size:] if offset==0 else words[:size]
  # Two independent scopes with either common positives and uncommon vetoes, or vice versa.
  rules=[rf'\b{a}\b~{b}' for a,b in zip(terms,denied)]
  for length in ('short','medium','long'):
   name=f'{lang}-{length}-{band}'
   docs=(base/f'{lang}-{length}-large.docs').read_bytes()
   write(name+'.docs',docs)
   write(name+'.rules',('\n'.join(rules)+'\n').encode())
   index.append(f'{name}\tmixed\t{len(docs.splitlines())}\t{len(rules)}')
   for api in ('is_match','batch_is_match'):
    cases.append(f'external/{name}/{api}')
   if lang in ('en','de','ro') and band=='middle':
    controls.extend(f'external/{name}/{api}' for api in ('find','match_ids_into','find_all_into'))
write('index.tsv',('\n'.join(index)+'\n').encode())
(d/'data.sha256').write_text('\n'.join(manifest)+'\n')
for label,c in [('veto',cases),('independent',controls)]:
 random.Random(389).shuffle(c)
 (d/f'plans/alt-{label}.txt').write_text('\n'.join(c)+'\n')
