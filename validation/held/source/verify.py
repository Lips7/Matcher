#!/usr/bin/env python3
"""Verify frozen artifacts and optional native_pair panels, without executing a worker."""
import argparse
import csv
import sys
import tempfile
from pathlib import Path
from collections import Counter
from generate import HERE, DEFAULT_REPO, DEFAULT_CACHE, SOURCES, APIS, sha, generate
import reference


def validate_files():
    hashes = {}
    for row in (HERE/"generated.sha256").read_text().splitlines():
        expected,name = row.split("  ",1)
        assert name not in hashes and sha((HERE/name).read_bytes())==expected, name
        hashes[name] = expected
    assert len(hashes)==60
    with (HERE/"reference.tsv").open() as fp:
        refs = {r["case"]:(r["docs"],r["proof"]) for r in csv.DictReader(fp,delimiter="\t")}
    with (HERE/"expected.tsv").open() as fp:
        lookup = list(csv.DictReader(fp,delimiter="\t"))
    assert len(refs)==25 and len(lookup)==200
    panels = {}
    for k in SOURCES:
        p = "held-"+k
        cells = (HERE/f"plans/{p}.txt").read_text().splitlines()
        expected = {r["cell"]:(r["units_per_pass"],r["proof"]) for r in lookup if r["panel"]==p}
        assert len(cells)==40 and list(expected)==cells
        for cell,v in expected.items():
            case,api = cell.rsplit("/",1)
            assert case.startswith("external/"+p+"-") and refs[case]==v and api in APIS
        panels[p] = expected
    assert len(set().union(*panels.values()))==200
    print(f"{len(hashes)} generated file hashes, {len(refs)} fixture references, {len(lookup)} unique cells checked")
    return panels,hashes


def validate_run(path, p, plan, expected, options):
    import native_report
    times = native_report.read(path, plan=plan)
    assert set(expected)==set(times), (p, set(expected)^set(times))
    coverage = Counter()
    with path.open() as fp:
        for row in csv.DictReader(fp,delimiter="\t"):
            cell = row["cell"]
            assert (row["units_per_pass"],row["proof"])==expected[cell], (path,cell)
            coverage[cell,int(row["pair"]),int(row["block"])] += 1
    assert coverage == Counter({(k,i,i*options.blocks+j):4 for k in expected for i in range(options.pairs)
                                for j in range(options.blocks)}),path
    print(f"{path} matches all {len(expected)} registered cells, proofs and block layouts")


if __name__ == "__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo",type=Path,default=DEFAULT_REPO)
    parser.add_argument("--cache",type=Path,default=DEFAULT_CACHE)
    parser.add_argument("--debroot",type=Path,default=Path("/"))
    parser.add_argument("--reproduce",action="store_true")
    parser.add_argument("--panel",choices=["held-"+k for k in SOURCES])
    parser.add_argument("--pairs",type=int)
    parser.add_argument("--blocks",type=int)
    parser.add_argument("runs",type=Path,nargs="*")
    options=parser.parse_args()
    panels,hashes=validate_files()
    if options.reproduce:
        with tempfile.TemporaryDirectory(prefix="held-replay-") as tmp:
            options.out=Path(tmp)
            generate(options)
            reference.run(options.repo,options.out)
            for f in list(hashes)+["generated.sha256","reference.tsv","expected.tsv"]:
                assert (options.out/f).read_bytes()==(HERE/f).read_bytes(),f
        print("Regenerated source splits, vocabulary, manifests, fixtures, plans and expected proofs match byte-for-byte")
    if options.runs:
        if not (options.panel and options.pairs and options.blocks):
            parser.error("supply --panel, --pairs and --blocks for saved worker runs")
        sys.path.insert(0,str(options.repo/"scripts/perf"))
        schedule={}
        for f in options.runs:
            validate_run(f,options.panel,schedule,panels[options.panel],options)

