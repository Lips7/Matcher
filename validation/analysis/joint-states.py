"""Offline simulation of retiring a compact DFA's full output list. Uses adjacent/count.py inputs."""
from pathlib import Path
from collections import Counter, defaultdict, deque
import re, sys
sys.path.insert(0, str(Path(__file__).resolve().parent / "adjacent"))
from count import args, fold, parse, roots, norm

def build(rows):
    edges = [{}]
    reports = [[]]
    for key in sorted(rows):
        node = 0
        for byte in fold(key).encode():
            if byte not in edges[node]:
                edges[node][byte] = len(edges)
                edges.append({})
                reports.append([])
            node = edges[node][byte]
        reports[node].append(key)
    fail = [0] * len(edges)
    queue = deque(edges[0].values())
    while queue:
        u = queue.popleft()
        reports[u].extend(reports[fail[u]])
        for x, v in edges[u].items():
            queue.append(v)
            f = fail[u]
            while f and x not in edges[f]:
                f = fail[f]
            fail[v] = edges[f].get(x, 0)
    def events(data):
        u = 0
        for end, x in enumerate(data, 1):
            while u and x not in edges[u]:
                u = fail[u]
            u = edges[u].get(x, 0)
            if reports[u]:
                yield u, end, reports[u]
    return sum(map(bool, reports)), events

def word(ch):
    return ch == '_' or ch.isalnum()

def sample(rows, events, overlap, doc):
    # All edits in this sample are ASCII case only. Every projected
    # byte and scalar boundary has identical source coordinates.
    text = fold(doc)
    data = text.encode()
    assert len(data) == len(doc.encode()) and len(text) == len(doc)
    point = {0: 0}
    offset = 0
    for i, ch in enumerate(text, 1):
        offset += len(ch.encode())
        point[offset] = i
    state_done = set()
    spelling_done = set()
    cached = set()
    counts = Counter()
    data_len = len(data)
    assert data_len <= 8192
    stride = (data_len - overlap) // 6
    first_width = data_len - 5 * stride
    lanes = [0] * 6
    s = Counter(docs=1, size=data_len)
    for state, end, keys in events(data):
        lanes[max(0, 1 + (end - first_width - 1) // stride)] += 1
        s['heads'] += 1
        s['hits'] += len(keys)
        if state in cached:
            s['cachedHeads'] += 1
            s['cachedHits'] += len(keys)
        if state in state_done:
            s['directHeads'] += 1
            s['directHits'] += len(keys)
        if all(k in spelling_done for k in keys):
            s['allDoneHeads'] += 1
        complete = True
        for k in keys:
            if k in spelling_done:
                s['spellingHits'] += 1
                # A state-only policy has no information about completions
                # reached under other states. Such counted facts cannot cross again.
                if any(t > 1 for raw, guard, t, alts in rows[k]):
                    complete = False
                    continue
            b, e = point[end - len(fold(k).encode())], point[end]
            good = True
            for raw, (left, right), t, alts in rows[k]:
                assert t == 1 or len(alts) == 1
                if ((raw and doc[b:e] != k)
                    or (left and b and word(text[b-1]))
                    or (right and e < len(text) and word(text[e]))):
                    good = False
                elif t > 1:
                    fact = (k, raw, left, right, t)
                    counts[fact] += 1
                    good &= counts[fact] == t
            if good:
                spelling_done.add(k)
            else:
                complete = False
        if state not in cached and all(k in spelling_done for k in keys):
            cached.add(state)
            s['writes'] += 1
        if complete:
            state_done.add(state)
    s['lostSkips'] = s['spellingHits'] - s['directHits']
    assert s['lostSkips'] >= 0
    s['remaining'] = s['hits'] - s['spellingHits']
    s['overflow'] = int(max(lanes) > 2048 // 6)
    return s

stats = defaultdict(Counter)
base = args.scratch / roots['novel'] / "external"
for line in (base / 'index.tsv').read_text().splitlines():
    name, kind, docs, n = line.split('\t')
    language, width, size = name.split('-')
    if width == 'short':
        continue
    rows = parse((base / (name + '.rules')).read_text().splitlines(), kind)
    keys = sorted(fold(k) for k in rows)
    folded = (len(keys) >= 4 and all(re.search('[a-z]', k) and not re.search('[A-Z]', k) for k in keys)
            and (len(keys) > 64 or sum(len(k.encode()) for k in keys) <= 512)
            and len({k[0] for k in keys if k[0].isascii()}) >= 4)
    if not folded:
        continue
    h, events = build(rows)
    overlap = max(len(k.encode()) for k in keys) - 1
    assert overlap < 64 and min(len(k.encode()) for k in keys) < 4
    s = Counter(groups=1)
    for doc in (base / (name + '.docs')).read_text().splitlines():
        if len(doc.encode()) < 384 or any(c in norm and not c.isascii() for c in doc):
            continue
        s += sample(rows, events, overlap, doc)
    for tag in ('all', size, 'first' if language in ('de','en') else 'hold'):
        r = stats[width, tag]
        r += s
        r['maxAcceptStates'] = max(r['maxAcceptStates'], h)
fields = 'groups docs size maxAcceptStates overflow heads hits spellingHits directHeads directHits allDoneHeads cachedHeads cachedHits writes remaining lostSkips'.split()
print('band group', *fields)
for (width, size), r in sorted(stats.items()):
    print(width, size, *(r[k] for k in fields))
