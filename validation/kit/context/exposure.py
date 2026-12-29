"""Check the archived UD sentence sources for any real projection cut."""
from argparse import ArgumentParser
from pathlib import Path
from collections import Counter
p=ArgumentParser(description=__doc__)
p.add_argument('--repo',type=Path,required=True)
p.add_argument('--natural',type=Path,required=True)
p.add_argument('--shift-inputs',type=Path,required=True)
p.add_argument('--tier-inputs',type=Path,required=True)
p.add_argument('--unseen-inputs',type=Path,required=True)
p.add_argument('--kit',type=Path,required=True)
a=p.parse_args()
m=dict(s.split('\t',1) for s in (a.repo/'matcher_rs/process_map/NORMALIZE.txt').read_text().split('\n') if s)
assert all(m.values())
chars={c for lang in ('ar','he','hi') for file in (a.natural/'external').glob(lang+'-short-*.rules') for c in file.read_text() if not c.isascii()}
triggers={k for k,v in m.items() if ord(k)>65535 or not chars.isdisjoint(v)}
print('letters',len(chars),'BMP trigger keys',sum(ord(k)<=65535 for k in triggers),'supplementary keys',sum(ord(k)>65535 for k in triggers))
seen=set()
total=Counter()
print('set files documents any_mapping nonascii_mapping direct_cut')
for name,folder,manifest,subset in [('shift',a.shift_inputs,'shift/inputs.sha256','test'),('unseen',a.unseen_inputs,'original.sha256','test'),('tier',a.tier_inputs,'tier_input.sha256','dev')]:
    cnt=Counter()
    for row in (a.kit/manifest).read_text().splitlines():
        file=Path(row.split()[-1]).name
        if not file.endswith('-ud-'+subset+'.conllu'):continue
        assert file not in seen
        seen.add(file)
        cnt['files']+=1
        with (folder/file).open() as f:
            for line in f:
                if not line.startswith('# text = '):continue
                text=line[9:].removesuffix('\n')
                hits={c for c in text if c in m}
                cnt.update(docs=1,edits=int(bool(hits)),barrier=int(any(not m[c].isascii() for c in hits)),cut=int(not triggers.isdisjoint(hits)))
    print(name,*(cnt[k] for k in ['files','docs','edits','barrier','cut']))
    total+=cnt
print('total',*(total[k] for k in ['files','docs','edits','barrier','cut']))
