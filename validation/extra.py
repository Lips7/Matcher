"""Reconstitute the paired threshold control and verify every input."""
import re,shutil
from hashlib import sha256
from pathlib import Path
root=Path(__file__).resolve().parent

def repeat(rule):
    assert rule and not any(x in rule for x in '{}|')
    parts=re.findall(r'(^|[&~])([^&~]+)',rule)
    assert len(parts)==2 and not parts[0][0] and parts[1][0] in ('&','~')
    return ''.join(op+term+('' if op=='~' else '{2,}') for op,term in parts)

def counters(out):
    target=out/'counted/data/external'
    target.mkdir(parents=True)
    index=[]
    for path in [out/'books/prepared/data/external',out/'vocabulary/data/external']:
        for row in (path/'index.tsv').read_text().splitlines():
            name,kind,nd,nr=row.split('\t')
            assert kind=='mixed'
            raw=(path/(name+'.rules')).read_text().splitlines()
            for prefix,rules in [('orig',raw),('two',list(map(repeat,raw)))]:
                case=f'{prefix}-{name}'
                shutil.copyfile(path/(name+'.docs'),target/(case+'.docs'))
                (target/(case+'.rules')).write_text(''.join(r+'\n' for r in rules))
                index.append(f'{case}\tmixed\t{nd}\t{nr}\n')
    (target/'index.tsv').write_text(''.join(index))
    shutil.copytree(root/'counted/plans',out/'counted/plans')
    for line in (root/'counted/input.sha256').read_text().splitlines():
        want,rel=line.split('  ',1)
        if sha256((out/rel).read_bytes()).hexdigest()!=want:raise ValueError(rel)
    return target.parent
