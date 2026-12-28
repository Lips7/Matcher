"""Check that all compared cells share a workload and that builds are fresh."""

import csv
import hashlib
import json
import sys
from pathlib import Path
from subprocess import check_output

R = Path(__file__).resolve().parent
H = R.parent
B = H.parent / "batchlab"


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def build(name, metadata=None, cached=False):
    exe = B / f"profile-horizon-{name}"
    meta = B / f"profile-horizon-{metadata or name}.json"
    statuses = {
        r["target"]["name"]: r["fresh"]
        for line in meta.read_text().splitlines()
        if (r := json.loads(line)).get("target", {}).get("name")
        in {"matcher_rs", "profile"}
    }
    assert statuses["matcher_rs"] == cached, (name, statuses)
    if not cached:
        assert not statuses["profile"]
    print(
        digest(exe),
        exe.name,
        statuses["matcher_rs"],
        statuses["profile"],
        meta.name,
        sep="\t",
    )
    return digest(exe)


def check(paths):
    cells = {}
    for path in paths:
        seq = {}
        with path.open() as rows:
            for r in csv.DictReader(rows, delimiter="\t"):
                ids = (r["units_per_pass"], r["proof"])
                assert cells.setdefault(r["cell"], ids) == ids
                seq[r["cell"]] = seq.get(r["cell"], 0) + 1
        assert all(n == 32 for n in seq.values())
        plan = path.stem[3:].rsplit("-", 2)[0]
        assert (H / "plans" / f"{plan}.txt").read_text().splitlines() == list(seq)
        print(digest(path), len(seq), path.name, sep="\t")
    return len(cells)


if __name__ == "__main__":
    print("sha256\tbinary\tcachedLibrary\tcachedBench\tbuildMetadata")
    a = build("plain")
    b = build("rr-base-avx2")
    c = build("rr-correct-avx2", "rr-row-rebuilt")
    d = build("rr-correct-native", "rr-row-compiled")
    e = build("rr-pick-native")
    f = build("rr-pick-avx2")
    assert len({a, b, c, d, e, f}) == 6
    assert b == build("rr-row-avx2", cached=True)
    build("rr-row-native", cached=True)
    print("sha256\tcells\tmeasurements")
    paths = sorted(
        p
        for p in (H / "runs").glob("rr-*.tsv")
        if not p.name.startswith("rr-rr-size-broad-")
    )
    assert len(paths) == 24
    assert check(paths) == 800
    for option, filename in [([], "panels.tsv"), (["--details"], "cells.tsv")]:
        out = check_output([sys.executable, R / "results.py", *option, *paths])
        (R / filename).write_bytes(out)
