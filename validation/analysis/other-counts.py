"""Model current ordered-DFA scans using source documents, without invoking a matcher."""
from collections import Counter, defaultdict
from pathlib import Path
from argparse import ArgumentParser
import csv, gzip, subprocess, io

parser = ArgumentParser(description=__doc__)
parser.add_argument('--repo', type=Path, default=Path('/workspace/Matcher'))
parser.add_argument('--scratch', type=Path, default=Path('/workspace/scratch'))
args = parser.parse_args()

def layout(n, m, lanes=4):
    stride = (n - m) // lanes
    return stride, n - lanes * stride

def events(raw, words, lanes):
    longest = max(map(len, words))
    stride, seam = layout(len(raw), longest-1, lanes)
    width = stride + seam
    by_end = defaultdict(list)
    for word in words:
        i = raw.find(word)
        while i >= 0:
            by_end[i + len(word)].append(word)
            i = raw.find(word, i+1)
    points = []
    for end in by_end:
        lane = max(0, (end-seam-1)//stride)
        step = end-lane*stride
        assert lane < lanes and step <= width and (lane==0 or step>seam)
        points.append((step, lane, end))
    return width, sorted(points), by_end

def first_cost(raw, words):
    width, points, by_end = events(raw, words, 4)
    visited = min((step for step, lane, _ in points if lane==0), default=width)
    candidate_ends = [end for step,lane,end in points if step<=visited]
    first = min(candidate_ends, default=None)
    assert first == min(by_end,default=None)
    active, latest, required = 4,0,0
    for step, lane, end in points:
        if step > visited or lane >= active:
            continue
        required += (step-latest)*active
        active,latest = lane,step
        if lane==0:
            break
    required += (visited-latest)*active
    columns = {step for step,lane,end in points if lane and step<=visited
               and not (step==visited and any(l==0 and s==visited for s,l,_ in points))}
    # A first accepted end can be beaten by a longer, earlier-starting spelling.
    # This counts actual winners that differ from the longest first-end match.
    changed = False
    if first:
        interval = (first-max(map(len,by_end[first])),first)
        winner = min((end-len(word),end) for end,spellings in by_end.items() for word in spellings)
        changed = interval != winner
    return Counter(docs=1, found=first is not None, firstZero=bool(first and first<=width),
                   columns=len(columns), withColumns=bool(columns), overflow=len(columns)>8,
                   refineWins=changed, steps=4*visited, bestCase=required)

def seam_cost(raw, words, lanes, target):
    n = len(raw)
    width = max(map(len,words))
    stride, old = layout(n, width-1, lanes)
    base = (old+stride)*lanes
    result = Counter(docs=1, bytes=n, cursorSteps=base)
    if target >= width-1:
        return result
    step, gap = layout(n, target, lanes)
    if gap >= old:
        return result
    alphabet = set(b''.join(words))
    checks = 0
    for i in range(1,lanes):
        for b in raw[i*step:i*step+gap]:
            checks += 1
            if b not in alphabet:
                break
        else:
            result['checks'] += checks
            return result
    delta = base - lanes*(step+gap)
    assert delta > 0
    result.update(admit=1, checks=checks, saved=delta)
    return result

first = defaultdict(Counter)
seam = defaultdict(Counter)
def classify(raw, words):
    maximum = max(map(len,words))
    leads = {w[0] for w in words}
    if not raw or len(raw)<128 or maximum>len(raw)//8:
        return False
    viable = lambda i:any(b in leads for b in raw[i:i+8])
    return viable(0) and all(viable(i*(len(raw)//4)+d) for i in (1,2,3) for d in (0,8))

def printrows(title, costs, keys):
    print(title)
    print('group', *keys)
    for k,v in sorted(costs.items()):
        print(k, *(v[key] for key in keys))

# Under all SIMD backends with <=64 rows, the window builder rejects these
# all-non-ASCII larger shared-lead sets. They use the filtered byte DFA.
real = args.scratch/'rethink/third/data/external'
for row in (real/'index.tsv').read_text().splitlines():
    name,kind,count,n = row.split()
    words = [s.encode() for s in (real/(name+'.rules')).read_text().splitlines()]
    if not (64<len(words)<=100 and len({w[0] for w in words})==1
            and min(w[0] for w in words)>127 and len({w.decode()[0] for w in words})>1):
        continue
    assert len(words)==int(n) and len(set(words))==len(words)
    for doc in (real/(name+'.docs')).read_text().splitlines():
        raw = doc.encode()
        while raw[:64].isascii() and raw:
            raw = raw[64:]
        if not classify(raw,words):
            continue
        if any(w in raw[:16] for w in words):
            continue
        result = first_cost(raw, words)
        first[name].update(result)
        first['total'].update(result)
printrows('FIRST after candidate and early probes, real literal subset', first,
          'docs found firstZero withColumns columns overflow refineWins steps bestCase'.split())

oldtrace = subprocess.check_output(['git','-C',args.repo,'show',
                                    'archive/matcher-ongoing-01:validation/main/unseen-trace.tsv.gz'])
trace = defaultdict(list)
for r in csv.DictReader(io.StringIO(gzip.decompress(oldtrace).decode()),delimiter='\t'):
    if r['api']=='find_all_into':
        trace[r['case']].append(r)
unseen = args.scratch/'continuum/main/unseen/data/external'
for cond, hist in sorted(trace.items()):
    if not int(hist[0]['full']):
        continue
    words = [s.encode() for s in (unseen/(cond+'.rules')).read_text().splitlines()]
    leads = {w[0] for w in words}
    filt = len(leads)<=3
    assert all(all(b>=128 for b in w) for w in words)
    for r,doc in zip(hist,(unseen/(cond+'.docs')).read_text().splitlines(),strict=True):
        if not int(r['lanes']):
            continue
        raw = doc.encode()
        n = next(i for i,c in enumerate(raw) if c in leads) if filt else next(i for i,c in enumerate(raw) if c>127)//64*64
        raw = raw[n:]
        assert len(raw)<=8192
        six = not filt and (len(raw)>=4096 or (max(map(len,words))<=len(raw)//12 and len(words)>len(raw)//4))
        for gap in (4,8,12,16,24):
            result=seam_cost(raw,words,6 if six else 4,gap)
            for key in [f'all-{gap:02}', f'{cond.split("-")[1]}-{gap:02}',f'lanes{6 if six else 4}-{gap:02}']:
                seam[key].update(result)
printrows('Seams with any absent byte, prior route widths and large-column assumption',seam,
          'docs bytes cursorSteps admit checks saved'.split())
