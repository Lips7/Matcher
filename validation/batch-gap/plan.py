"""Freeze fixture selection from archived signatures, without reading timing values."""
import csv, hashlib, io, re, sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCRATCH = Path('/workspace/scratch')
ARCHIVE = HERE.parents[1] / 'eleventh'
PERF = Path('/workspace/Matcher/scripts/perf')
WORKER = SCRATCH / 'batchlab/profile-on-views11'
APIS = ('batch_is_match', 'batch_find', 'batch_match_ids', 'batch_find_all')
INPUTS = (
    ('probe', 'novel-b novel-hold-b', 'case', 'continuum/unstable/novel'),
    ('probe', 'natural-cjk-batch natural-other-batch', 'natural', 'rethink/mine/compounds'),
    ('probe', 'language-b', 'rank', 'continuum/unstable/language'),
    ('exposure', 'rules-batch', 'rules', 'horizon/scope-log/ordinary'),
    ('exposure', 'fresh-batch', 'western', 'flow/data'),
    ('exposure', 'confirm-batch', 'western', 'flow/confirm-log/work/data'),
    ('exposure', 'hold-batch', 'western', 'horizon/hold/data'),
    ('reading', 'books-*', 'books', 'ongoing/eleventh/books/fixed/data'),
)

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def lines(path):
    return path.read_bytes().removesuffix(b'\n').split(b'\n')

def table(rows):
    buf = io.StringIO()
    out = csv.DictWriter(buf, fieldnames=list(rows[0]), delimiter='\t', lineterminator='\n')
    out.writeheader()
    out.writerows(rows)
    return buf.getvalue()

def selectors(row):
    for i, api in enumerate(APIS):
        for mode, ctrl, trial in [('owned', 'rows,rows', 'rows,batch'), ('reuse', 'batch,batch', 'batch,reuse')][:1+(i>=2)]:
            base = 'external/' + row['fixture'] + '/' + api + '@'
            yield mode, api, base + ctrl + ':' + str(row['size']), base + trial + ':' + str(row['size'])

def generate():
    strata = defaultdict(lambda: defaultdict(dict))
    files = {WORKER, PERF/'native_pair.py', PERF/'native_report.py'}
    worker_sha = sha(WORKER)
    for source, panels, family, data in INPUTS:
        root = SCRATCH / data / 'external'
        files.add(root/'index.tsv')
        index = {s[0]:s[1:] for s in csv.reader((root/'index.tsv').read_text().splitlines(),delimiter='\t')}
        if '*' in panels:
            panels = ' '.join(sorted(p.stem for p in (ARCHIVE/source/'plans').glob(panels+'.txt')))
        for panel in panels.split():
            prefix = ARCHIVE / source / 'runs' / (panel+'-views11')
            plan = ARCHIVE / source / 'plans' / (panel+'.txt')
            files.update([plan, prefix.with_suffix('.digests'), prefix.with_suffix('.tsv'),prefix.with_suffix('.done')])
            frozen = {Path(p).name:h for h,p in [s.split() for s in prefix.with_suffix('.digests').read_text().splitlines()]}
            assert prefix.with_suffix('.done').exists() and frozen[WORKER.name]==worker_sha and frozen[plan.name]==sha(plan)
            signatures = {}
            with prefix.with_suffix('.tsv').open() as f:
                for row in csv.DictReader(f,delimiter='\t'):
                    cell = row['cell']
                    signature = int(row['units_per_pass']),row['proof']
                    assert signatures.setdefault(cell,signature)==signature
            assert set(signatures)==set(plan.read_text().splitlines())
            for name in sorted({c.split('/')[1] for c in signatures if c.startswith('external/') and c.endswith('/batch_is_match')}):
                kind, units, terms = index[name]
                assert kind=='mixed'
                sig = {signatures[f'external/{name}/{api}'] for api in APIS}
                assert len(sig)==1 and next(iter(sig))[0]==int(units)
                _, proof=next(iter(sig))
                _, width, shape = re.split('-(short|medium|long)-',name)
                # Endpoint ranks span sparse and frequent terms. Pool both extra-language ranks.
                if family=='natural' and shape.endswith('512'):continue
                stratum=family+'-'+('ranked' if family=='rank' else shape)
                rules=root/(name+'.rules')
                files.add(rules)
                fingerprint=sha(rules)
                assert width not in strata[stratum][fingerprint]
                strata[stratum][fingerprint][width]=dict(family=family,stratum=stratum,width=width,
                    source=source,panel=panel,fixture=name,data=data,terms=int(terms),
                    docs=int(units),proof=proof,rules_sha256=fingerprint)
    # Neither filenames nor language identifiers enter the ordering.
    chosen=[]
    controls=defaultdict(list)
    for stratum,candidates in sorted(strata.items()):
        assert all(set(v)=={'short','medium','long'} for v in candidates.values())
        triple=candidates[min(candidates)]
        chosen.extend([triple['short'],triple['medium']])
        controls[triple['long']['family']].append(triple['long'])
    for family, choices in sorted(controls.items()):
        chosen.append(min(choices,key=lambda r:r['rules_sha256']))
    assert len(strata)==17 and len(chosen)==40
    for r in chosen:
        root=SCRATCH/r['data']/'external'
        file=root/(r['fixture']+'.docs')
        files.add(file)
        docs=lines(file)
        assert len(docs)==r['docs'] and all(docs)
        assert len(lines(root/(r['fixture']+'.rules')))==r['terms']
        size=min(24,len(docs))
        parts=[docs[i:i+size] for i in range(0,len(docs),size)]
        r.update(size=size,chunks=len(parts),tail=len(docs)%size,bytes=sum(map(len,docs)),
                 short_rows=sum(len(d)<384 for d in docs),
                 possible_chunks=sum(sum(len(d)<384 for d in part)>=8 for part in parts),
                 docs_sha256=sha(file))
    cells=[dict(fixture=r['fixture'],mode=m,api=api,control=aa,comparison=ab)
           for r in chosen for m,api,aa,ab in selectors(r)]
    assert len(cells)==240 and len({v[k] for v in cells for k in ('control','comparison')})==480
    return {'plan.tsv':table(chosen), 'cells.tsv':table(cells),
            'inputs.sha256':''.join(f'{sha(p)}  {p}\n' for p in sorted(files))}

def read_plan():
    with (HERE/'plan.tsv').open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

if __name__=='__main__':
    assert sys.argv[1:] in ([],['--freeze'])
    for name, content in generate().items():
        path=HERE/name
        if sys.argv[1:]:
            with path.open('x') as f:f.write(content)
        else:
            assert path.read_text()==content, name
        print(sha(path),name)
