"""Attribute existing miss-patch results using archived scalar traces. No matcher run."""
import collections, csv, gzip, io, math, statistics, subprocess, sys
from pathlib import Path
root = Path(__file__).resolve().parent
repo = Path('/workspace/Matcher')
data = Path('/workspace/scratch/continuum/main/unseen/data/external')
sys.path.insert(0,str(repo/'scripts/perf'))
import native_report as nr

raw = subprocess.check_output(['git','-C',repo,'show','archive/matcher-ongoing-01:validation/main/unseen-trace.tsv.gz'])
traces = collections.defaultdict(list)
for row in csv.DictReader(io.StringIO(gzip.decompress(raw).decode()), delimiter='\t'):
    traces[row['case'], row['api']].append(row)

def route(case, api):
    rows = traces[case, api]
    if not any(int(row['walk']) for row in rows):
        return 'aux' if any(int(row['full']) for row in rows) else 'other'
    assert all(row['index'].startswith('dense.') for row in rows)
    return 'dense'

def proxy(key):
    _, case, api = key.split('/')
    return case, 'is_match' if api.removeprefix('batch_') in ['is_match','find'] else 'find_all_into'

counts = collections.defaultdict(collections.Counter)
for (case, api), rows in traces.items():
    if route(case, api) != 'dense':
        continue
    words = (data/(case+'.rules')).read_text().splitlines()
    docs = (data/(case+'.docs')).read_text().splitlines()
    chars = set(''.join(words))
    leads = set(word.encode()[0] for word in words)
    counter = counts[case, api]
    for row in rows:
        if not int(row['walk']):
            continue
        text = docs[int(row['doc'])]
        assert len(text.encode()) == int(row['size'])
        if row['index']=='dense.leads':
            start = next(i for i, c in enumerate(text) if c.encode()[0] in leads)
        else:
            assert row['index']=='dense.nonascii'
            start = next(i for i, c in enumerate(text) if not c.isascii()) // 64 * 64
        scan = text[start:start + int(row['steps'])]
        assert len(scan.encode()) == int(row["bytes"]), (row, start, scan[:50], text[:80])
        absent = [c for c in scan if c not in chars]
        assert len(absent) == int(row['zero'])
        counter.update(steps=len(scan), zero=len(absent), space=absent.count(' '),
                       ascii=sum(c.isascii() for c in absent), walks=1, nozero=int(not absent))
for api in ('is_match','find_all_into'):
    cc = [v for (k, a), v in counts.items() if a == api]
    s = sum(cc, collections.Counter())
    zs = [c['zero']/c['steps'] for c in cc]
    print(api, len(cc), s, f"zero {s['zero']/s['steps']:.2%} ({min(zs):.2%}–{max(zs):.2%}), space {s['space']/s['zero']:.2%}, ascii {s['ascii']/s['zero']:.2%}")

for panel in ('unseen','unseen-batch'):
    base, plan = {}, {}
    runs = root/'trials/runs'
    control = nr.read(runs/f'{panel}-aa.tsv',plan=plan)
    sample = nr.read(runs/f'{panel}-miss.tsv',plan=plan,baselines=base)
    def show(group, filt):
        cells = {k:v for k,v in sample.items() if filt(*proxy(k))}
        _, n, cpu, wall, low, high = nr.summarize(cells, nr.drift(control))
        unit, replay = [nr.cost_mix(cells,base,replay=r)[0] for r in (False,True)]
        def unitcost(keys):
            return sum(base[k][1][0]/base[k][0] for k in keys)
        print(f'{panel:12} {group:25} {n:3d} {cpu:+6.2%} {wall:+6.2%} {low:3d} {high:3d} {unit:+6.2%} {replay:+6.2%} {unitcost(cells)/unitcost(sample):6.2%}')
    print('panel group cells cpu wall low high one-doc replay share-of-one-doc')
    show('all',lambda k,a:True)
    show('inactive',lambda k,a:route(k,a)!='dense')
    for r in ['dense','aux','other']:
        show(r,lambda k,a:route(k,a)==r)
    for size in ['192','1024']:
        for api in ['is_match','find_all_into']:
            show(f'{size} {api}',lambda k,a:route(k,a)=='dense' and k.endswith(size) and a==api)
    for n in [2,3]:
        show(f'{n}-byte dense',lambda k,a:route(k,a)=='dense' and (3 if k.split('-')[0] in ('ka','mr','ta') else 2)==n)
