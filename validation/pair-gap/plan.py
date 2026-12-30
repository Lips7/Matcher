"""Freeze the census, rule bytes, document bytes and archived fixture proofs offline."""
import argparse
import csv
import hashlib
import io
import os
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
ONGOING = HERE.parents[1]
SCRATCH = ONGOING.parent
T = ONGOING / "thirteenth"
PERF = SCRATCH.parent / "Matcher/scripts/perf"
BIN = {k: SCRATCH / "batchlab" / ("profile-on-" + k) for k in ("views11", "batch13", "batchbudget13")}
PANELS = {
    "rules-batch": "horizon/scope-log/ordinary",
    "fresh-batch": "flow/data",
    "confirm-batch": "flow/confirm-log/work/data",
    "hold-batch": "horizon/hold/data",
    **{"held-" + k: "ongoing/tenth/held/data" for k in ("git", "gtk", "vim")},
}
COMPLETE = ("batch_match_ids", "batch_find_all")
CONTROLS = ("batch_is_match", "batch_find")
CHUNK = 24
EXPECTED = {"short": (42, 5334, 4806), "medium": (42, 3150, 1624), "software": (9, 2304, 2124)}


def need(ok, reason):
    if not ok:
        raise ValueError(reason)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def stable(key):
    return hashlib.sha256(("pair-gap/v1/" + key).encode()).hexdigest()


def read_tsv(path):
    with path.open(newline="") as f:
        yield from csv.DictReader(f, delimiter="\t")


def tsv(rows):
    f = io.StringIO()
    w = csv.DictWriter(f, list(rows[0]), delimiter="\t", lineterminator="\n")
    w.writeheader()
    w.writerows(rows)
    return f.getvalue()


def archive(panel, pins):
    directory = T / "packets"
    plan = directory / "plans" / (panel + ".txt")
    run, digest, done = [directory / "runs" / (panel + "-aa." + ext) for ext in ("tsv", "digests", "done")]
    pins.update([plan, run, digest, done])
    old = BIN["views11"]
    need([line.split() for line in digest.read_text().splitlines()] ==
         [[sha(old), str(old)]] * 2 + [[sha(plan), str(plan)]], panel + " reference digests")
    selectors = plan.read_text().splitlines()
    entries, sides = {}, defaultdict(set)
    for r in read_tsv(run):
        key = r["cell"]
        value = (int(r["units_per_pass"]), r["proof"])
        need(entries.setdefault(key, value) == value, key + " changed proof")
        sides[key].add(r["side"])
    need(set(selectors) == entries.keys() and len(selectors) == len(entries), panel + " archived coverage")
    need(all(s == {"0", "1"} for s in sides.values()), panel + " both sides")
    return entries


def snapshot():
    counts, census = T / "batch13-count.tsv", T / "batch13-census.txt"
    pins = {counts, census, PERF / "native_pair.py", *BIN.values()}
    need(all(os.access(p, os.X_OK) for p in BIN.values()), "missing worker")
    need(len({sha(p) for p in BIN.values()}) == 3, "distinct worker binaries required")
    accepted = {}
    fields = "quads folded direct limits nonascii masks uncounted docs accepted noevents original copies groups bytes legal crossing".split()
    for line in census.read_text().splitlines():
        if line.startswith("STAT ") and not line.endswith(" none"):
            _, name, *values = line.split()
            stats = dict(zip(fields, map(int, values), strict=True))
            if stats["accepted"]:
                need(name not in accepted and stats["quads"] and stats["folded"] and not stats["direct"], name)
                accepted[name] = stats
    metadata = {}
    for panel, data in PANELS.items():
        proofs = archive(panel, pins)
        path = SCRATCH / data / "external"
        index = path / "index.tsv"
        pins.add(index)
        for line in index.read_text().splitlines():
            name, kind, docs, rules = line.split("\t")
            if name not in accepted or f"external/{name}/batch_find_all" not in proofs:
                continue
            need(name not in metadata and kind == "mixed", name + " fixture type")
            docs, rules = int(docs), int(rules)
            units, proof = {proofs[f"external/{name}/{api}"] for api in COMPLETE + CONTROLS}.pop()
            need(units == docs >= CHUNK and all(proofs[f"external/{name}/{api}"] == (docs, proof)
                 for api in COMPLETE + CONTROLS), name + " reference units/proof")
            dp, rp = path / (name + ".docs"), path / (name + ".rules")
            for file, n in ((dp, docs), (rp, rules)):
                pins.add(file)
                need(len(file.read_bytes().removesuffix(b"\n").split(b"\n")) == n, file)
            width = "short" if "-short-" in name else "medium" if "-medium-" in name else "software"
            metadata[name] = dict(fixture=name, width=width, panel=panel, shape=name.split("-", 2)[2],
                                  data=data, rules=rules, docs=docs, chunk=CHUNK, tail=docs % CHUNK,
                                  proof=proof, rules_sha=sha(rp), docs_sha=sha(dp))
    rows = {}
    for count in read_tsv(counts):
        name = count["name"]
        if name.startswith("total-"):
            continue
        r = metadata[name]
        need(name not in rows and int(count["docs"]) == r["docs"], name)
        r["family"] = count["family"]
        for k in "docs accepted noevents groups bytes legal crossing".split():
            need(int(count[k]) == accepted[name][k], (name, k))
        for k in "accepted groups bytes rowBlocks tileBlocks rowSuffix tileSuffix creditSuffix".split():
            r[k] = int(count[k])
        rows[name] = r
    need(rows.keys() == accepted.keys() == metadata.keys(), "census and panel mismatch")
    strata = defaultdict(list)
    for name, r in rows.items():
        if r["width"] == "short":
            other = rows[name.replace("-short-", "-medium-")]
            need(r["rules_sha"] == other["rules_sha"], name + " unmatched rules")
            strata[r["panel"], r["shape"]].append((r["rules_sha"], name))
    chosen = {min(items)[1] for items in strata.values()}
    need(len(chosen) == 10, "screen dictionary strata")
    for name, r in rows.items():
        r["screen"] = int(r["width"] == "software" or name.replace("-medium-", "-short-") in chosen)
    for width, expected in EXPECTED.items():
        group = [r for r in rows.values() if r["width"] == width]
        actual = (len(group), sum(r["docs"] for r in group), sum(r["accepted"] for r in group))
        need(actual == expected, (width, actual, expected))
    ordered = sorted(rows.values(), key=lambda r: (-r["screen"], stable(r["fixture"])))
    return {"plan.tsv": tsv(ordered), "inputs.sha256": "".join(f"{sha(p)}  {p}\n" for p in sorted(pins))}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--freeze", action="store_true")
    args = parser.parse_args()
    files = snapshot()
    if args.freeze:
        need(all(not (HERE / f).exists() for f in files), "snapshot already exists")
        for name, data in files.items():
            with (HERE / name).open("x") as f:
                f.write(data)
    for name, data in files.items():
        need((HERE / name).read_bytes() == data.encode(), name + " differs")
        print(sha(HERE / name), name)
