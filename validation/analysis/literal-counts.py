"""Offline triage of vocabulary paths, release samples and alphabet counts.

Reads raw archived TSVs from git using --repo. Pass --data with the directory
containing the generated unseen panel's external/index.tsv. No matcher is run.
"""
from argparse import ArgumentParser
from collections import Counter, defaultdict
import csv, gzip, io, math, statistics, subprocess, sys

from pathlib import Path

p = ArgumentParser(description=__doc__)
p.add_argument('--repo', type=Path, default=Path('/workspace/Matcher'))
p.add_argument('--data', type=Path, default=Path('/workspace/scratch/continuum/main/unseen/data'))
args = p.parse_args()
sys.path.insert(0, str(args.repo / 'scripts/perf'))
import native_report as report

def archive(n, name):
    tag = f'archive/matcher-ongoing-{n:02d}:validation/{name}'
    return subprocess.check_output(['git', '-C', args.repo, 'show', tag])

class Source:
    def __init__(self, n, name):
        self.data = archive(n, name).decode()
    def open(self):
        return io.StringIO(self.data)

trace = defaultdict(list)
rows = gzip.decompress(archive(1, 'main/unseen-trace.tsv.gz')).decode()
for r in csv.DictReader(io.StringIO(rows), delimiter='\t'):
    trace[r['case'], r['api']].append(r)

def docset(case, api):
    return trace[case, 'find_all_into' if api in ('find_all', 'match_ids') else 'is_match']

def total(rows, fld):
    return sum(int(row[fld]) for row in rows)

data = args.data / 'external'
pair = set()
print('Static widths and measured release-01 routes. First-call columns refer to is_match only.')
print('case alphabet bytes rows table aux witnessSteps/doc modelMiss% shortAllModelMiss% docsW12%')
for file in sorted(data.glob('*-short-*.rules')):
    case = file.stem
    key = case.replace('-short-', '-')
    words = file.read_text().splitlines()
    alphabet = set(''.join(words))
    widths = sorted({len(ch.encode()) for ch in alphabet})
    texts = []
    witness, complete = [], []
    for size in ['short', 'medium', 'long']:
        name = case.replace('-short-', f'-{size}-')
        docs = (data / (name+'.docs')).read_text().splitlines()
        assert (data / (name + '.rules')).read_text().splitlines() == words
        texts.extend(docs)
        observed = trace[name,'is_match']
        assert list(map(lambda x: int(x['size']), observed)) == [len(t.encode()) for t in docs]
        witness.extend(observed)
        if size == 'short':
            complete = trace[name,'find_all_into']
        if widths == [2]:
            pair.add(name)
    first = witness[0]
    chars = ''.join(texts)
    def miss(x):
        return total(x,'lru_miss') / max(total(x,'steps'), 1)
    print(key, len(alphabet), widths, first['index'], first['nrows'], first['table_bytes'],
          first['full_table'], f"{total(witness, 'steps')/len(witness):.1f}",
          f"{miss(witness):.1%}", f"{miss(complete):.1%}",
          f"{sum(len(c.encode())<=2 for c in chars)/len(chars):.2%}")

def api_of(k):
    return k.split('/')[-1].removeprefix('batch_').removesuffix('_into')

def cpu(pairs):
    return math.expm1(statistics.median(r[0] for r in pairs))

for panel in ['unseen','unseen-batch']:
    data_by_build = {}
    for stage, kind, build in [(1,'main','release'), (2,'cumulative','terminal'),
                               (2,'cumulative','reports'),(3,'cumulative','polish')]:
        path = f'{kind}/runs/{panel}'
        layout, base = {}, {}
        control = report.read(Source(stage, path+'-aa.tsv'), plan=layout)
        sample = report.read(Source(stage, path+'-'+build+'.tsv'), plan=layout, baselines=base)
        data_by_build[build] = sample, report.drift(control)
    def route(k):
        case = k.split('/')[1]
        if case not in pair:
            return 'other'
        rows = docset(case, api_of(k))
        if total(rows,'full') == len(rows):
            return 'byte'
        assert total(rows,'walk') == len(rows), k
        return 'scalar'
    if panel == 'unseen':
        single_price = {k: (base[k][1][0]/base[k][0], base[k][1][0]) for k in sample}
    print(panel, 'c85ef090 -> 2467f682, per-cell CPU cost shares before change')
    print('route subset fixtures cells geometric unit replay faster slower unitShare replayShare')
    for stage in ('scalar','byte','other','all'):
        for subset in ('all','192','1024','is_match','find','find_all','match_ids'):
            cells = {k:v for k,v in sample.items() if (stage == 'all' or route(k) == stage)
                     and (subset == 'all' or k.split('/')[1].endswith('n'+subset) or api_of(k)==subset)}
            if not cells:
                continue
            fixtures,n,c,w,low,high = report.summarize(cells, report.drift(control))
            def price(keys, replay):
                return sum(base[k][1][0]/(1 if replay else base[k][0]) for k in keys)
            print(stage,subset,fixtures,n,f'{c:+.2%}',
                  *(f'{report.cost_mix(cells,base,replay=v)[0]:+.2%}' for v in [False,True]),
                  low,high,*(f'{price(cells,v)/price(sample,v):.1%}' for v in [False,True]))
    print('positive flags, CPU vs c85ef090 in release terminal reports polish, * marks both clocks up')
    for k in sorted(sample):
        if report.direction(sample[k], report.drift(control)) != 1:
            continue
        rows = docset(k.split('/')[1], api_of(k))
        print(k, route(k), len(rows), 'rows', total(rows,'walk'), 'walks', total(rows,'full'), 'full',
              *(f'{cpu(s[k]):+.1%}' + ('*' if report.direction(s[k], noise)>0 else '')
                for s,noise in data_by_build.values()))

# Reconstruct the full-DFA scans without executing the query engine. The trace
# counts byte cursor advances, including warm-up and any serial replay.
def exhaustive_paths(root):
    for name in sorted(pair):
        lang, size, rank = name.split('-')
        if size == 'short':
            continue
        words = [s.encode() for s in (root / (name+'.rules')).read_text().splitlines()]
        leads = {w[0] for w in words}
        filtered = len(leads) <= 3
        assert len({w[:3] for w in words}) > 1
        maximum = max(map(len, words))
        docs = (root / (name + '.docs')).read_text().splitlines()
        observed = trace[name,'find_all_into']
        for text, prior in zip(docs, observed):
            doc = text.encode()
            # CharStart::Leads or CharStart::NonAscii, then Start::NonAscii.
            non_ascii = next(i for i, b in enumerate(doc) if b > 127)
            offset = next(i for i,b in enumerate(doc) if b in leads) if filtered else non_ascii // 64 * 64
            raw = doc[offset:]
            n = len(raw)
            assert 128 <= n <= 8192
            six = not filtered and (n >= 4096 or
                                    (maximum <= n // 12 and len(words) > n // 4))
            def viable(start):
                return any(c in leads for c in raw[start:start+8])
            four = not six and (
                (not filtered and maximum <= n // 4)
                or (filtered and maximum <= n // 8 and viable(0)
                    and all(viable(i*(n//4)+k) for i in (1,2,3) for k in (0,8))))
            assert int(six or four) == int(prior['lanes']), (name, prior['doc'], n, maximum)
            ends = defaultdict(list)
            for idx,w in enumerate(words):
                at = raw.find(w)
                while at != -1:
                    ends[at+len(w)].append(idx)
                    at = raw.find(w, at+1)
            unique = len({p for keys in ends.values() for p in keys})
            assert unique == int(prior['results'])
            advances = int(prior['byte_dfa'])
            replay = serial = extra = n_overlap = 0
            improved = first = 0
            if six or four:
                lanes = 6 if six else 4
                stride = (n-maximum+1)//lanes
                overlap = n - lanes * stride
                width = stride + overlap
                columns = set()
                events = []
                for end in ends:
                    lane = max(0, (end - overlap - 1)//stride)
                    step = end - lane*stride
                    if lane > 0:
                        columns.add(step)
                    events.append((step, lane, end))
                if four and len(columns) > 8:
                    replay = 1
                    done = sorted(columns)[8]
                    serial = n-done + min(maximum-1, done)
                    predicted = 4*done + serial
                else:
                    predicted = lanes*width
                assert predicted == advances, (name, prior['doc'], predicted, advances)
                # If accepting lanes were delivered immediately, an earlier end
                # can improve a previously seen pattern. Stop on a dominated
                # pattern because its entire suffix chain is then dominated.
                best = {}
                for step,lane,end in sorted(events):
                    for pattern in sorted(ends[end], key=lambda p:-len(words[p])):
                        if pattern in best and best[pattern] <= end:
                            break
                        if pattern in best:
                            improved += 1
                        else:
                            first += 1
                        best[pattern] = end
                expect = {p:min(e for e,ids in ends.items() if p in ids) for p in best}
                assert len(best) == unique and best == expect
                extra = advances - lanes*width
                n_overlap = lanes*width - n
            eligible = n>=128 and maximum<=64 and maximum <= n//12 and (
                not filtered or (viable(0)
                and all(viable(i*(n//4)+k) for i in (1,2,3) for k in (0,8))))
            proposed = advances
            reduced = 0
            if eligible:
                step = (n - maximum + 1) // 6
                warm = n - 6*step
                counts = Counter(max(0,(end - warm - 1)//step) for end in ends)
                assert max(counts.values(),default=0) <= 2048//6
                assert unique < len(words)
                proposed = 6*(step+warm)
                reduced = serial
            route = ('six' if six else 'four' if four else 'serial')
            yield name, rank, size, filtered, route, Counter(
                docs=1, bytes=n, transitions=advances, ends=len(ends), reports=sum(map(len,ends.values())),
                distinct=unique, replayRows=replay, serial=serial, overlap=n_overlap,
                extraAdvances=extra, updates=improved,
                admitted=int(eligible), changed=int(eligible and not six),
                replaysAvoided=int(eligible and replay), serialAvoided=reduced, proposed=proposed)

results = list(exhaustive_paths(args.data / 'external'))
print('Auxiliary one-document scan. Asserted per-document trace and independently matched literal spans.')
print('route rows bytes transitions matchEnds occurrences distinct replayRows serialTransitions overlap replayDelta earlierUpdates admitted changed replaysAvoided serialAvoided estimatedTransitions')
for kind in ('all','four','six','serial','filtered','unfiltered','medium','long','rank0n192','rank512n1024'):
    cases = [row for name,rank,size,filt,route,row in results
             if kind in ('all', route, rank, size, 'filtered' if filt else 'unfiltered')]
    if cases: print(kind, *(sum(r[k] for r in cases) for k in results[0][-1]))
print('case ordered4 six serial replayRows serialTransitions transitions fourNoReplayTransitions proposedTransitions')
for name in sorted({r[0] for r in results}):
    rows = [(route,row) for case,_,_,_,route,row in results if name==case]
    c = sum((r for _,r in rows), Counter())
    print(name, *(sum(route==target for route,_ in rows) for target in ('four','six','serial')),
          c['replayRows'],c['serial'],c['transitions'],c['transitions']-c['extraAdvances'], c['proposed'])

print('Baseline CPU shares by route among all 180 single vocabulary cells (complete calls only)')
for width in ('medium','long','both'):
    for group in ('filtered','unfiltered','both'):
        target = {name for name,rank,size,filt,route,row in results if
                  (width in (size,'both') and (group=='both' or (group=='filtered')==filt))}
        chosen = [v for k,v in single_price.items() if
                  k.split('/')[1] in target and api_of(k) in ('match_ids','find_all')]
        print(width, group, *(f'{sum(t[i] for t in chosen)/sum(t[i] for t in single_price.values()):.2%}'
                              for i in (0,1)))
