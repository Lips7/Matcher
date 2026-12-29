#!/usr/bin/env python3
"""Generate independent expected external proofs for this restricted expression grammar."""
from pathlib import Path
import argparse
import csv
import hashlib
import re
import struct
from generate import APIS, SOURCES, HERE, DEFAULT_REPO, table

SEED = 0xcbf29ce484222325


def fold(h, b):
    for octet in b:
        h = ((h^octet)*0x100000001b3)&0xffffffffffffffff
    return h


def size(n):
    return struct.pack("<Q", n)


def view(doc, mapping):
    # Retain the source byte interval of each scalar in the expanded view.
    out, spans = [], []
    start = 0
    for ch in doc:
        end = start+len(ch.encode())
        s = mapping.get(ch, ch)
        assert s
        out.append(s)
        spans.extend([(start,end)] * len(s))
        start = end
    return "".join(out),spans


def first(v, word, guard=False):
    s, spans = v
    def is_word(pos):
        return 0<=pos<len(s) and (s[pos]=="_" or s[pos].isalnum())
    pos = s.find(word)
    while pos != -1:
        end = pos+len(word)
        if not guard or not (is_word(pos-1) or is_word(end)):
            return spans[pos][0],spans[end-1][1]
        pos = s.find(word, pos+1)
    return None


def parse(rule, normalized):
    a, op, b = re.split("([&~])",rule)
    guarded = a.startswith(r"\b")
    if guarded:
        assert a.endswith(r"\b")
        a = a[2:-2]
    assert a.isalpha() and b.isalpha() and a!=b
    raw = rule.encode()
    return a,guarded,op,b,normalized,struct.pack("<HBQ",4 if normalized else 0,1,len(raw))+raw


def check_case(family, rules, docs, mapping):
    parsed = [parse(r,family=="mixed" and i%2==1) for i,r in enumerate(rules)]
    d = fold(SEED,size(len(rules)))
    for i,rule in enumerate(parsed):
        d = fold(d,struct.pack("<I",i)+rule[-1])
    h = SEED
    docs_hit = hits = total = 0
    for doc in docs:
        assert doc
        b = doc.encode()
        total += len(b)
        h = fold(h,size(len(b))+b)
        found = []
        variants = [view(doc,{}),view(doc,mapping)]
        for rid,(a,guard,op,b,norm,meta) in enumerate(parsed):
            text = variants[norm]
            left = first(text,a,guard)
            if left is None:
                continue
            right = first(text,b)
            if op=="&":
                if right is None:
                    continue
                interval = min(left[0],right[0]),max(left[1],right[1])
            elif right is None:
                interval = left
            else:
                continue
            found.append(struct.pack("<IQQ",rid,*interval)+meta)
        docs_hit += bool(found)
        hits += len(found)
        h = fold(h,size(len(found))+b"".join(found))
    return total,docs_hit,hits,f"{h:016x}",f"{d:016x}",f"{fold(d,size(h)):016x}"


def run(repo, out):
    norm = (repo/"matcher_rs/process_map/NORMALIZE.txt").read_bytes()
    with (HERE/"sources.tsv").open(encoding="utf-8") as f:
        row = next(r for r in csv.DictReader(f,delimiter="\t") if r["id"]=="map")
        assert hashlib.sha256(norm).hexdigest()==row["sha256"]
    mapping = dict(line.split("\t",1) for line in norm.decode().splitlines())
    data = out/"data/external"
    rows = [("case","docs","bytes","matching_docs","hits","result_digest","rule_digest","proof")]
    reference = {}
    for line in (data/"index.tsv").read_text().splitlines():
        name, family, count, width = line.split("\t")
        assert family in ("mixed","expression")
        rules, docs = [(data/(name+"."+ext)).read_bytes().decode().removesuffix("\n").split("\n")
                       for ext in ("rules","docs")]
        assert len(rules)==int(width) and len(docs)==int(count)
        stats = check_case(family,rules,docs,mapping)
        case = "external/"+name
        assert case not in reference
        rows.append((case,count,*stats))
        reference[case] = count,stats[-1]
    assert len(reference)==25
    table(out/"reference.tsv",rows)
    planned = [("panel","cell","units_per_pass","proof")]
    full = {case+"/"+api for case in reference for api in APIS}
    for source in SOURCES:
        panel = "held-"+source
        cells = (out/f"plans/{panel}.txt").read_text().splitlines()
        assert len(cells)==40
        for cell in cells:
            assert cell.startswith("external/"+panel+"-")
            full.remove(cell)
            planned.append((panel,cell,*reference[cell.rsplit("/",1)[0]]))
    assert not full and len(planned)==201
    table(out/"expected.tsv",planned)
    print("Independent expected values computed for 25 cases and all 200 plan cells")


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--repo",type=Path,default=DEFAULT_REPO)
    p.add_argument("--out",type=Path,default=HERE)
    a = p.parse_args()
    run(a.repo,a.out)

