"""Read existing trained vocabulary and held-out docs. No sampled labels."""
from pathlib import Path
import random,hashlib
p=Path(__file__).parent.resolve()
flow=p.parents[1]/"flow"
out=p/"data"/"external"
out.mkdir(parents=True,exist_ok=True)
rows=[]; cases=[]; hashes=[]
def put(file,text):
    f=out/file
    f.write_text(text)
    hashes.append(f"{hashlib.sha256(f.read_bytes()).hexdigest()}  {file}")
for lang in ["de","en","fr","es","nl","it"]:
    base=flow/("data" if lang in ["de","en","es"] else "confirm-log/work/data")/"external"
    words=list(dict.fromkeys(w.lower() for w in (base/f"{lang}-short-large.rules").read_text().splitlines() if w.isalpha() and w.isascii()))
    def w(i):return r"\b"+words[i]+r"\b"
    count=256
    families={
        "veto":[f"{w(i//32)}~{w(12+i)}" for i in range(count)],
        "reversed":[f"{w(12+i)}~{w(i//32)}" for i in range(count)],
        "late":[f"{w(i//32)}&{w(1024+i)}" for i in range(count)],
        "wide":[f"{w(i%8)}&{w(8+i//32)}&{w(16+i%16)}&{w(32+i)}&{w(288+i%32)}&{w(320+i)}" for i in range(count)],
        "multi":[f"{w(i%8)}&{w(8+i//32)}&{w(16+i%16)}&{w(32+i)}" for i in range(count)],
    }
    for family,rules in families.items():
        assert len(rules)==len(set(rules))
        for size in ["short","medium","long"]:
            docs=(base/f"{lang}-{size}-mixed.docs").read_text()
            case=f"{lang}-{size}-{family}"
            put(case+'.docs',docs)
            put(case+'.rules','\n'.join(rules)+'\n')
            rows.append(f"{case}\tmixed\t{len(docs.splitlines())}\t{len(rules)}")
            cases.append(f"external/{case}/is_match")
put('index.tsv','\n'.join(rows)+'\n')
random.Random(526).shuffle(cases)
(p/'cases.txt').write_text('\n'.join(cases)+'\n')
(p/'data.sha256').write_text('\n'.join(hashes)+'\n')
