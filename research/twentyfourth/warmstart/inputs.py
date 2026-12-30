"""Narrow grammar reader for these archived fixture families only."""
from collections import deque
from hashlib import sha256
from pathlib import Path
import csv, os, re, sys

here = Path(__file__).resolve().parent
S = Path(os.environ.get("MATCHER_RESEARCH", "/workspace/scratch"))
repo = Path(os.environ.get("MATCHER_REPO", "/workspace/Matcher"))
families = {
    "case": "continuum/unstable/novel",
    "rules": "horizon/scope-log/ordinary",
    "west": "flow/data",
    "confirm": "flow/confirm-log/work/data",
    "hold": "horizon/hold/data",
    "books": "ongoing/eleventh/books/fixed/data",
    "vocab": "ongoing/twelfth/vocabulary/prepared/data",
}
norm = (repo / "matcher_rs/process_map/NORMALIZE.txt").read_bytes()
assert sha256(norm).hexdigest() == "213d1eb579b7b88cdd1ddf6eb20234c66d3a958b58e8c07bfc799ab85dae3ca3"
fold = str.maketrans(dict(row.split("\t") for row in norm.decode().splitlines()))

def dictionary(lines):
    # The supplied mixed fixtures alternate raw and normalized rules.
    # Normalize both for the joint scanner. Deduplicate identical keys
    # only for this state model. They share a trie path and accepting end.
    groups = {}
    for i, line in enumerate(lines):
        for part in re.split(r"[&~]",line):
            for term in part.removesuffix("{2,}").split("|"):
                if term.startswith(r"\b"):
                    assert term.endswith(r"\b")
                    term=term[2:-2]
                assert term and not any(x in term for x in "{}\\")
                if i % 2:
                    term=term.translate(fold)
                groups[term.translate(fold)]=None
    return list(groups)

class Machine:
    """Lexical DFA state reference with fallback through explicit failure links."""
    def __init__(self, keys):
        edges = self.edges = [{}]
        ends = self.ends = [False]
        for k in keys:
            u = 0
            for b in k:
                if b not in edges[u]:
                    edges[u][b] = len(edges)
                    edges.append({})
                    ends.append(False)
                u = edges[u][b]
            ends[u] = True
        fail = self.fail = [0] * len(edges)
        queue = deque(edges[0].values())
        while queue:
            u = queue.popleft()
            ends[u] |= ends[fail[u]]
            for byte, child in edges[u].items():
                s = fail[u]
                while s and byte not in edges[s]:
                    s = fail[s]
                fail[child] = edges[s].get(byte, 0)
                queue.append(child)

def names():
    for family, sub in families.items():
        root = S / sub / "external"
        index = root / "index.tsv"
        for row in index.read_text().splitlines():
            name,kind,nd,nw = row.split("\t")
            if kind != 'mixed' or not ('-short-' in name or '-medium-' in name):
                continue
            yield family, name, int(nd), int(nw), index, root / (name+'.rules'), root / (name+'.docs')

def hashes():
    files = {path for *_,index,rules,docs in names() for path in (index,rules,docs)}
    for path in sorted(files):
        print(sha256(path.read_bytes()).hexdigest(), path.relative_to(S).as_posix(), sep="  ")

def extract(path):
    print("name", "calls", sep="\t")
    found = {}
    with path.open() as fp:
        for row in csv.DictReader(fp,delimiter="\t"):
            if row["cell"].endswith("/find_all_into") and "scan_lanes::<4" in row["function"]:
                name = row["cell"].split("/")[1]
                assert name not in found
                found[name] = row["calls"]
    assert len(found)==9
    for name, calls in sorted(found.items()):
        print(name, calls, sep="\t")

def calls():
    with (here / 'calls.tsv').open() as fp:
        return {r["name"]:float(r["calls"]) for r in csv.DictReader(fp,delimiter="\t")}

if __name__=='__main__':
    if len(sys.argv)>1:
        extract(Path(sys.argv[1]))
    else:
        hashes()
