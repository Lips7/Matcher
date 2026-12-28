#!/usr/bin/env python3
"""Verify archived Callgrind and paired native validation data."""
import csv
import math
import statistics as st
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent

sys.path.insert(0, str(ROOT.parent / "scripts" / "perf"))
import native_report as native


def rows(path):
    with path.open(newline="") as f:
        reader = csv.DictReader(f, delimiter="\t")
        if not reader.fieldnames:
            raise ValueError(f"empty TSV: {path}")
        return list(reader)


def callgrind(path):
    result = {}
    for row in rows(path):
        key = (row["suite"], row["case"], row["query"])
        value = (row["units"], row["proof"], int(row["Ir"]))
        if key in result:
            raise ValueError(f"duplicate Callgrind key in {path}: {key}")
        result[key] = value
    if not result:
        raise ValueError(f"empty Callgrind file: {path}")
    return result


def check_callgrind(candidate="final"):
    work = ROOT / "work"
    proofs = {}
    grouped = defaultdict(list)
    bases = sorted(work.glob("*-base.tsv"))
    if not bases:
        raise ValueError(f"no Callgrind baselines in {work}")
    for base in bases:
        final = work / base.name.replace("-base.tsv", f"-{candidate}.tsv")
        if not final.is_file():
            raise ValueError(f"missing paired Callgrind file: {final}")
        before, after = callgrind(base), callgrind(final)
        if before.keys() != after.keys():
            raise ValueError(f"Callgrind key mismatch: {base}")
        for key, (units, proof, old_ir) in before.items():
            new_units, new_proof, new_ir = after[key]
            if (units, proof) != (new_units, new_proof):
                raise ValueError(f"Callgrind proof changed for {key}")
            name = "/".join(key)
            if name in proofs:
                raise ValueError(f"overlapping Callgrind groups: {name}")
            proofs[name] = (units, proof)
            api = key[-1]
            kind = "batch" if api.startswith("batch_") else "build" if api == "build" else "single"
            grouped[kind].append(new_ir / old_ir)
    if len(proofs) != 2266:
        raise ValueError(f"expected 2266 Callgrind signatures, found {len(proofs)}")
    print("Callgrind cells and unweighted geometric mean Ir change")
    for kind, ratios in sorted(grouped.items()):
        print(kind, len(ratios), f"{st.geometric_mean(ratios) - 1:+.2%}")
    return proofs


def external_proofs():
    expected = ROOT / "logs/expected.tsv"
    observed = ROOT / "logs/observed.tsv"
    if expected.read_bytes() != observed.read_bytes():
        raise ValueError("logs/expected.tsv and logs/observed.tsv differ")
    result = {}
    for row in rows(expected):
        if row["suite"] != "external":
            raise ValueError(f"unexpected suite in external proof file: {row['suite']}")
        case = row["case"]
        signature = (row["docs"], row["comparison"])
        if f"external/{case}" in result:
            raise ValueError(f"duplicate external proof: {case}")
        result[f"external/{case}"] = signature
    if len(result) != 72:
        raise ValueError(f"expected 72 external proofs, found {len(result)}")
    known = rows(ROOT / "logs/known.tsv")
    if len(known) != 63:
        raise ValueError("missing earlier external fixtures")
    for row in known:
        key = f"external/{row['case']}"
        if key in result:
            raise ValueError(f"duplicate external case {key}")
        result[key] = (row["docs"], row["comparison"])
    return result


def validate_run(path, plan_path, plan_state, signatures, label, pairs=2):
    plan_cells = plan_path.read_text().splitlines()
    cells = native.read(path, plan=plan_state)
    if list(cells) != plan_cells:
        raise ValueError(f"{label}: cells do not match planned order in {plan_path}")
    grouped = defaultdict(list)
    for row in rows(path):
        grouped[row["cell"]].append(row)
    for cell in plan_cells:
        samples = grouped[cell]
        if len({int(r["pair"]) for r in samples}) != pairs:
            raise ValueError(f"{label}: expected {pairs} process pairs for {cell}")
        if len(cells[cell]) != pairs or len(samples) != pairs * 4 * 4:
            raise ValueError(f"{label}: wrong pair count for {cell}")
        suite_case = cell.partition("@")[0]
        signature_key = "/".join(suite_case.split("/")[:2]) if suite_case.startswith("external/") else suite_case
        sig = signatures.get(signature_key)
        if suite_case.startswith(("filter/", "filter-held/")) or (label.split()[0] in ("scripts","bursts","decoys") and suite_case.startswith("external/")):
            # Benchmark-only generated dictionaries have no Callgrind row.
            # Their control worker supplies the expected units and proof.
            first = samples[0]
            sig = signatures.setdefault(signature_key, (first["units_per_pass"], first["proof"]))
        if sig is None:
            raise ValueError(f"{label}: no archived signature for {suite_case}")
        first = samples[0]
        if (first["units_per_pass"], first["proof"]) != sig:
            raise ValueError(f"{label}: worker signature mismatch for {cell}")
    return cells


def emit(name, cells, noise):
    if not cells:
        return
    count, n, cpu, wall, low, high = native.summarize(cells, noise)
    medians = sorted(st.median(pair[0] for pair in pairs) for pairs in cells.values())
    p90 = medians[math.ceil(.9 * len(medians)) - 1]
    print(name, count, n, f"{cpu:+.2%}", f"{wall:+.2%}", low, high, n-low-high,
          f"{math.expm1(st.median(medians)):+.2%}", f"{math.expm1(p90):+.2%}", sep="\t")


def main():
    signatures = check_callgrind()
    signatures.update(external_proofs())
    print("Native cost changes with equal weight per fixture")
    print("panel\tcases\tcells\tCPU\twall\tlower\thigher\tother\tmedian CPU\tp90 CPU")
    for panel in ("batch", "singles", "shapes", "fresh"):
        plan_state = {}
        control_plan = ROOT / "plans" / ("shapes-control.txt" if panel == "shapes" else f"{panel}.txt")
        comparison_plan = ROOT / "plans" / f"{panel}.txt"
        control = validate_run(ROOT / "runs" / f"{panel}-aa.tsv", control_plan, plan_state, signatures, panel+" aa")
        compare = validate_run(ROOT / "runs" / f"{panel}-ab.tsv", comparison_plan, plan_state, signatures, panel+" ab")
        noise = native.drift(control)
        emit(panel, compare, noise)
        for query in sorted({k.rsplit("/",1)[1].split("@")[0] for k in compare}):
            emit(f"{panel} {query}", {k:v for k,v in compare.items() if k.rsplit("/",1)[1].split("@")[0] == query}, noise)
        if panel == "batch":
            nonsynthetic = {k:v for k,v in compare.items() if not k.startswith("batch/")}
            emit("batch excluding batch/ synthetic", nonsynthetic, noise)
        if panel == "fresh":
            for flag in (False,True):
                emit("fresh " + ("batch" if flag else "single"), {k:v for k,v in compare.items() if ("/batch_" in k)==flag},noise)
            for pivot in (1,2):
                fields = {k:k.split('/')[1].split('-',2)[pivot] for k in compare}
                for group in sorted(set(fields.values())):
                    emit(f"fresh {group}", {k:v for k,v in compare.items() if fields[k] == group}, noise)
        if panel in ("batch", "singles"):
            for source in ["varied", "corpus"]:
                emit(f"{panel} {source}", {k:v for k,v in compare.items() if k.startswith(source)}, noise)
    plan_state = {}
    control = validate_run(ROOT / "runs/paths-aa.tsv", ROOT / "plans/paths-control.txt", plan_state, signatures, "paths aa", pairs=3)
    for label in ("old", "final"):
        result = validate_run(ROOT / f"runs/paths-{label}.tsv", ROOT / "plans/paths.txt", plan_state, signatures, f"paths {label}", pairs=3)
        emit(f"paths-{label}", result, native.drift(control))
        for base in ("batch", "rows"):
            emit(f"paths-{label} reference={base}", {k:v for k,v in result.items() if "@" + base + "," in k}, native.drift(control))
        for typ in sorted({cell.rsplit("/",1)[-1].partition("@")[0] for cell in result}):
            emit(f"paths-{label} type={typ}", {k:v for k,v in result.items() if k.rsplit("/",1)[-1].partition("@")[0] == typ}, native.drift(control))

    optional = ROOT / "panels.tsv"
    if optional.exists():
        for row in rows(optional):
            group, control_name, comparison_name = row["group"], row["control"], row["comparison"]
            pairs = int(row["pairs"])
            plan_state = {}
            control = validate_run(ROOT / row["control"], ROOT / row["control_plan"], plan_state, signatures, group+" control", pairs)
            comp = validate_run(ROOT / row["comparison"], ROOT / row["comparison_plan"], plan_state, signatures, group+" comparison", pairs)
            noise = native.drift(control)
            emit(group, comp, noise)
            if group == "outside":
                for label, probes in (("corpus",False),("probes",True)):
                    emit(f"outside {label}", {k:v for k,v in comp.items() if k.startswith("external/probe-") == probes},noise)
            if group == "extended":
                for name in ("extra", "postcards", "danger"):
                    cases = set((ROOT / f"plans/{name}.txt").read_text().splitlines())
                    emit(f"extended {name}", {k:comp[k] for k in cases}, noise)
            if group in ("fresh-repeat", "guarded"):
                emit(group+" normalized positions", {k:v for k,v in comp.items() if "-norm/" in k and
                     k.rsplit("/",1)[1] in ["find", "find_all_into", "batch_find", "batch_find_all"]},noise)
            if group == "guarded":
                emit(group+" single", {k:v for k,v in comp.items() if "/batch_" not in k}, noise)

if __name__ == "__main__":
    main()
