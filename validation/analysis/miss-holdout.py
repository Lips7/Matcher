"""Offline dense scalar exposure and paired contrasts on the 4c093421 literal panels."""
from argparse import ArgumentParser
from collections import Counter, defaultdict
from math import expm1
from pathlib import Path
from statistics import mean, median
import sys

HERE = Path(__file__).resolve().parent
parser = ArgumentParser(description=__doc__)
parser.add_argument('--repo', type=Path, default=Path('/workspace/Matcher'))
parser.add_argument('--shift-data', type=Path, default=HERE/'shift/data')
parser.add_argument('--paired-data', type=Path, default=HERE/'paired')
parser.add_argument('--runs', type=Path, default=HERE/'trials/runs')
parser.add_argument('--paired-runs', type=Path, default=HERE/'pilot/runs')
parser.add_argument('--variant', default='miss')
parser.add_argument('--shift-only', action='store_true')
parser.add_argument('--verify-traces', type=Path, help='directory of optional off-clock literal traces')
args = parser.parse_args()
sys.path.insert(0, str(args.repo/'scripts/perf'))
import native_report as nr

def pow2(n):
    return 1 << (n - 1).bit_length()

def prefix_index(encoded):
    # PrefixIndex::build_at. The 64-successor cap is part of admission.
    if not all(6 <= len(w) <= 64 and w[0] >> 4 == 14 and w[3] >> 4 == 14 for w in encoded):
        return False
    if len({w.decode()[-1] for w in encoded}) == 1:
        return False
    target = len(encoded) // 4
    if len({w[:3] for w in encoded}) < target:
        if min(map(len, encoded)) < 9 or len({w[:6] for w in encoded}) < target:
            return False
    bits = (pow2(len(encoded))*32).bit_length() - 1
    buckets = Counter()
    for word in encoded:
        raw = int.from_bytes(word[:8], 'little')
        key = raw ^ (word[8] << 24) if len(word) >= 9 else raw << 16
        bucket = ((key * 0x9e3779b97f4a7c15) % (1<<64)) >> (65-bits)
        buckets[bucket] += 1
    return max(buckets.values()) <= 64

def plan(words):
    assert 128 <= len(words) <= 1024 and words == sorted(set(words))
    # A mixed ASCII-initial dictionary here has strictly fewer than the
    # 1,024 non-ASCII initials required for a mixed Charwise fallback.
    if words[0][0].isascii():
        return 'ascii-start', 0, False
    encoded = [w.encode() for w in words]
    if prefix_index(encoded):
        return 'prefix', 0, False
    # Assert all other dictionaries prove Charwise with disjoint scalars.
    assert all(all(ord(c)<=65535 for c in w) and
               sum(not c.isascii() for c in w)*2 >= len(w) for w in words)
    sets, used = 0, set()
    for word in words:
        if used.isdisjoint(word):
            sets += 1
            used.update(word)
    assert sets >= 4
    rows = len({w[:i] for w in words for i in range(len(w))})
    size = 4*rows*(1+len(set(''.join(words))))
    assert size <= 2<<20
    width = pow2(1 + len(set(b''.join(encoded))))
    states = len({w[:i] for w in encoded for i in range(len(w)+1)})
    aux = all(w[0] & 0xe0 == 0xc0 for w in encoded) and 4*states*width <= 2<<20
    return 'dense',size,aux

def check_control(name, words, docs):
    # Every manipulated scalar returns the machine to root. Prefix of
    # 64 fixed-width scalars, then an identical suffix in each variant.
    lang, mode, mask, rank = name.split('-')
    alpha = set(''.join(words))
    initials = {w[0] for w in words}
    pairs = {w[:2] for w in words}
    assert min(map(len, words)) >= 2
    width = len(words[0][0].encode())
    slots = 32 if mode == 'live' else 64
    zeros = {'known':0, 'rare':slots//4, 'half':slots//2,
             'cluster':slots//2, 'absent':slots}[mask]
    for i, doc in enumerate(docs):
        head, tail = doc[:64], doc[64:]
        assert len(head.encode()) == 64*width and all(len(c.encode())==width for c in head)
        assert tail == (words[i] if i%2 else '')
        assert sum(c not in alpha for c in head) == zeros
        if mode == 'live':
            assert all(head[j] in initials and head[j+1] not in initials and
                       head[j:j+2] not in pairs for j in range(0,64,2))
        else:
            assert initials.isdisjoint(head)

def load_inputs(directory, synthetic):
    source = directory/'external'
    routes, counts, plans = {}, {}, {}
    for row in (source/'index.tsv').read_text().splitlines():
        name, kind, n, size = row.split('\t')
        band = name.split('-')[1]
        words = (source/(name+'.rules')).read_text().splitlines()
        docs = (source/(name+'.docs')).read_text().splitlines()
        assert kind == 'literal' and len(words) == int(size) and len(docs) == int(n)
        assert all((len(d.encode()) >= 256) == (band == 'medium') for d in docs)
        route, table, aux = plan(sorted(words))
        if synthetic:
            assert route == 'dense'
            check_control(name, words, docs)
        label = name if synthetic else name.replace('-'+band+'-', '-')
        assert plans.setdefault(label, (route,table,aux)) == (route,table,aux)
        routes[name,'first'] = route
        routes[name,'all'] = 'aux' if aux and band == 'medium' else route
        if route != 'dense':
            continue
        alpha = set(''.join(words))
        leads = {w.encode()[0] for w in words}
        assert 1 <= len(leads) <= 3
        for mode in ('first','all'):
            if routes[name,mode] != 'dense':
                continue
            c = counts[name,mode] = Counter()
            for doc in docs:
                start = next((i for i,ch in enumerate(doc) if ch.encode()[0] in leads),len(doc))
                if start == len(doc):
                    c.update(skips=1)
                    continue
                text = doc[start:]
                if mode == 'first':
                    # Earliest accepting end. Any later earliest-start
                    # refinement uses the untouched sparse step().
                    end = min((at+len(w) for w in words if (at:=text.find(w))>=0),
                              default=len(text))
                    text = text[:end]
                else:
                    # No early termination from exhausting the dictionary.
                    assert any(w not in text for w in words)
                absent = [ch for ch in text if ch not in alpha]
                c.update(steps=len(text), zeros=len(absent), space=absent.count(' '),
                         ascii=sum(ch.isascii() for ch in absent), walks=1, clean=int(not absent))
            assert c['walks'] > 0
            if synthetic:
                assert not c['skips']
    if not synthetic:
        print('Dictionary plans',Counter(v[0] for v in plans.values()))
        print('Dense dictionary, allocation bytes, auxiliary byte table')
        for label,(route,table,aux) in sorted(plans.items()):
            if route == 'dense':
                print(label,table,aux)
        print('Walk model, treating is_match/find and ids/positions once each')
        for mode in ('first','all'):
            for lang in ['*']+sorted({name.split('-')[0] for name,m in counts if m == mode}):
                c = sum((v for (name,m),v in counts.items() if m == mode and
                         (lang == '*' or name.split('-')[0] == lang)),Counter())
                print(f"{mode:5} {lang:7} steps {c['steps']:6} walks {c['walks']:4} skipped {c['skips']:3}"
                      f" clean {c['clean']:3} zero {c['zeros']/c['steps']:6.2%}"
                      f" ascii/zero {c['ascii']/c['zeros']:6.2%} spaces/zero {c['space']/c['zeros']:6.2%}")
    if args.verify_traces:
        trace = 'paired' if synthetic else 'shift'
        source = args.verify_traces/f'miss-holdout-{trace}-trace.txt'
        lines = source.read_text().splitlines()
        exposed = 0
        for line in lines[1:]:
            name,api,rows,results,calls,steps,zeros,ascii_count,*rest = line.split()
            mode = 'first' if api in ('is_match','find') else 'all'
            assert bool(int(calls)) == (routes[name,mode] == 'dense'),line
            if int(calls):
                exposed += 1
                c = counts[name,mode]
                assert (c['walks'],c['steps'],c['zeros'],c['ascii']) == tuple(map(int,(calls,steps,zeros,ascii_count))),line
        assert len(lines)-1 == 2*len(routes)
        print('Matched off-clock single-call trace',trace,len(lines)-1,'cells',exposed,'exposed')
    return routes, counts

def read(directory, panels):
    base, cells, flags = {}, {}, {}
    for panel in panels:
        plan = {}
        control = nr.read(directory/f'{panel}-aa.tsv',plan=plan)
        rows = nr.read(directory/f'{panel}-{args.variant}.tsv',plan=plan,baselines=base)
        noise = nr.drift(control)
        assert not (cells.keys() & rows.keys()) and rows.keys() == control.keys()
        cells.update(rows)
        flags.update({k:nr.direction(v,noise) for k,v in rows.items()})
        print(panel,'A/A p90 CPU wall', *(f'{expm1(v):.2%}' for v in noise))
    return cells, base, flags

def log_cpu(pairs):
    return median(x for x,_ in pairs)

def describe(source, routes, synthetic=False):
    cells, base, flags = source
    labels = defaultdict(dict)
    def cost(keys):
        return sum(base[key][1][0]/base[key][0] for key in keys)
    print('Group, cells, fixtureCPU, cellCPU, fixtureWall, unitCPU, replayCPU, down, up, baselineShare')
    for key, pairs in cells.items():
        _, name, api = key.split('/')
        api = api.removeprefix('batch_')
        mode = 'first' if api in ('is_match','find') else 'all'
        route = routes[name,mode]
        lang,band,*_,rank = name.split('-')
        groups = ['panel', route]
        if not synthetic:
            if route == 'dense':
                groups += [mode,api,lang,band,rank]
            else:
                groups += ['inactive']
        else:
            mask = name.split('-')[2]
            groups += [band,mask,band+' '+mask]
            if mask == 'half' and band == 'live':
                groups += ['live half '+api]
        for label in groups:
            labels[label][key] = pairs
    for label,sub in labels.items():
        f,n,c,w,*_ = nr.summarize(sub,(0,0))
        unit,replay = [nr.cost_mix(sub,base,replay=r)[0] for r in (False,True)]
        down,up = [sum(flags[k]==v for k in sub) for v in (-1,1)]
        print(f'{label:26} {n:4} {c:+7.2%} {expm1(mean(map(log_cpu,sub.values()))):+7.2%}'
              f' {w:+7.2%} {unit:+7.2%} {replay:+7.2%} {down:3} {up:3} {cost(sub)/cost(cells):6.2%}')
    print('Slower beyond A/A, route, CPU, baseline ns/document, CPU delta ns/document')
    for k in sorted(cells):
        if flags[k] == 1:
            ns = base[k][1][0]/base[k][0]
            delta = expm1(log_cpu(cells[k]))
            print(k, 'active' if k in labels['dense'] else 'inactive',
                  f'{delta:+.2%} {ns:.1f} {ns*delta:+.1f}')
    if synthetic:
        print('Treatment log-ratio contrasts, matched by language, dictionary, state and API')
        for band in ['root','live']:
            for a,b in [('rare','known'),('half','known'),('cluster','known'),('absent','known'),('half','cluster')]:
                delta = [log_cpu(v)-log_cpu(cells[k.replace('-'+a+'-','-'+b+'-')])
                        for k,v in labels[band+' '+a].items()]
                print(f'{band:5} {a:8} vs {b:8} {expm1(mean(delta)):+7.2%} {sum(d<0 for d in delta)}/{len(delta)} lower')
    else:
        print('Exposed dictionary changes by rank and size')
        for tag in sorted({k.split('/')[1].split('-')[0]+' '+k.split('/')[1].split('-')[-1] for k in labels['dense']}):
            lang,rank = tag.split()
            sub = {k:v for k,v in labels[lang].items() if k in labels[rank]}
            print(f'{tag:24} {expm1(mean(map(log_cpu,sub.values()))):+7.2%}')

routes, counts = load_inputs(args.shift_data,False)
for panels in [('shift-short','shift-medium'),('shift-batch',)]:
    describe(read(args.runs,panels), routes)
if args.shift_only:
    sys.exit(0)
print('Synthetic diagnostic only')
routes, counts = load_inputs(args.paired_data,True)
describe(read(args.paired_runs,['paired']),routes,True)
