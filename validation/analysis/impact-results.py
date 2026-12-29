"""Recompute dictionary-specific prefix effects using only archived counters and paired TSVs."""
import argparse
import csv
import hashlib
import math
import statistics as st
import sys
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
S = HERE.parents[1]
sys.path.insert(0, str(S.parent / "Matcher/scripts/perf"))
import native_report as n

CJK = ("natural-cjk", "natural-cjk-batch")
JOBS = {"impact13": "impacts", "reuse13": "recheck", "batch13": "packets", "batchbudget13": "packets", "full13": "translation"}
BASE = "0469aeb386ae56092c7906250a1860fb6d822cc2150ced52f31bd6d96f3be2ac"


def read(path):
    with path.open() as f:
        yield from csv.DictReader(f, delimiter="\t")


def write(path, rows):
    with path.open("w") as f:
        writer = csv.DictWriter(f, list(rows[0]), delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


DICT = {r["dictionary"] for r in read(HERE / "impact/dicts.tsv")}
assert len(DICT) == 15
assert sha(HERE.parent / "fifteenth/costs/weights.tsv") == "3f1b221dc0c0dac426f078c36d5fa81f5ae2262b98f4db889b55e138bd7b8a07"
weights = defaultdict(dict)
for r in read(HERE.parent / "fifteenth/costs/weights.tsv"):
    assert int(r["draws"]) >= 2
    weights[r["panel"]][r["cell"]] = r
assert sum(map(len, weights.values())) == 3096


def eligible(name):
    return name.replace("-short-", "-medium-").replace("-long-", "-medium-") in DICT


def remainder(data, offset):
    # mapping/mod.rs changed_suffix first skips 8-byte chunks with at most one UTF-8 lead.
    while offset < len(data) and data[offset] & 192 == 128:
        offset += 1
    chars = len(data[offset:].decode())
    checks = words = 0
    while offset + 8 <= len(data):
        leads = sum(b >= 192 for b in data[offset:offset + 8])
        if leads > 1:
            break
        words += 1
        checks += leads
        offset += 8
    while offset < len(data) and data[offset] & 192 == 128:
        offset += 1
    return chars, words, checks + len(data[offset:].decode())


def static():
    prefix = "nonascii_fold_vbmi64_"
    docs = {}
    totals, unique = defaultdict(Counter), defaultdict(set)
    for r in read(HERE / "coverage/documents.tsv"):
        name = r["dataset"]
        if r["panel"] != "probe" or not eligible(name):
            continue
        if name not in docs:
            docs[name] = (S / "rethink/mine/compounds/external" / (name + ".docs")).read_bytes().split(b"\n")
        data = docs[name][int(r["doc"])]
        assert hashlib.sha256(data).hexdigest() == r["doc_sha256"]
        lang, size = r["language"], r["size"]
        if len(data) < 128:
            assert size == "short"
            continue
        assert r["input_nonascii"] == "1" and r[prefix + "status"] == "no_key"
        blocks, verified, dense, chars = [int(r[prefix + k]) for k in ("blocks", "verified", "dense_byte", "scalar_chars")]
        assert int(r["nonascii_fold_key_present"]) == 0
        offset = dense if dense >= 0 else 64 * blocks
        oldchars, skips, checks = remainder(data, offset)
        assert oldchars == chars
        counts = dict(rows=1, nbytes=len(data), old_blocks=blocks, dense=int(dense >= 0), verified=verified,
                      residual_chars=chars, word_skips=skips, residual_checks=checks, total_checks=verified + checks,
                      new_blocks=(len(data) - 2 + 63) // 64, other_mask_hits=int(r["nonascii_normalize_key_key_present"]))
        for key in ((lang, size), (lang, "all"), ("all", "all")):
            totals[key].update(counts)
            unique[key].add(r["doc_sha256"])
    assert totals["all", "all"]["rows"] == 1356 and totals["all", "all"]["new_blocks"] == 22047
    return [dict(language=k[0], size=k[1], distinct=len(unique[k]), **totals[k]) for k in sorted(totals)]


def done(root, panel, tag):
    return all((root / "runs" / f"{panel}-{v}.done").exists() for v in (tag, "aa"))


def sample(tag, panels):
    root = HERE / JOBS[tag]
    table, binaries = [], set()
    for panel in panels:
        assert done(root, panel, tag), (root, panel, "await completed archive")
        p = root / "runs" / f"{panel}-{tag}.tsv"
        a = root / "runs" / f"{panel}-aa.tsv"
        plan = root / "plans" / f"{panel}.txt"
        for src, ver in ((p, tag), (a, "views11")):
            base, cand, plan_hash = [line.split() for line in src.with_suffix(".digests").read_text().splitlines()]
            assert base[0] == BASE and plan_hash[0] == sha(plan) and cand[1].endswith("/profile-on-" + ver)
            if src == p:
                binaries.add(cand[0])
            else:
                assert cand[0] == BASE
        schedule = {}
        control = n.read(a, plan=schedule)
        data = n.read(p, plan=schedule)
        assert data.keys() == control.keys() == set(plan.read_text().splitlines())
        noise = n.drift(control)
        seen = set()
        for r in read(p):
            k = r["cell"]
            if k not in weights[panel]:
                assert panel.endswith("-eval") and "/batch_" in k
                continue
            if k in seen:
                continue
            seen.add(k)
            wt = weights[panel][k]
            assert all(wt[f] == r[g] for f, g in (("proof", "proof"), ("cpu", "cpu"), ("units", "units_per_pass")))
            _, name, method = k.split("/")
            lang, width, shape = name.split("-", 2)
            api = method.removeprefix("batch_").removesuffix("_into")
            pairs = data[k]
            assert len(pairs) == 2
            cpu, wall = map(st.median, zip(*pairs))
            aa, aw = map(st.median, zip(*control[k]))
            table.append(dict(worker=tag, panel=panel, fixture=name, api=api, lang=lang, width=width, shape=shape,
                              kind="batch" if method.startswith("batch_") else "single",
                              complete=api in ("find_all", "match_ids"), cjk=panel in CJK, prefix=eligible(name),
                              active=eligible(name) and width != "short", weight=float(wt["ns"]), units=int(wt["units"]),
                              cpu=math.expm1(cpu), wall=math.expm1(wall), cpu_log=cpu, aa=math.expm1(aa),
                              aa_log=aa, pair0=math.expm1(pairs[0][0]), pair1=math.expm1(pairs[1][0]),
                              direction=n.direction(pairs, noise), aa_cpu_floor=math.expm1(noise[0]),
                              aa_wall_floor=math.expm1(noise[1]), pair_both_down=all(t[0] < -noise[0] for t in pairs)))
        assert seen == weights[panel].keys()
    assert len(binaries) == 1
    return table


def by_dictionary(table):
    for kind in ("single", "batch"):
        for lang in ("ja", "zh", "ko"):
            subset = [r for r in table if r["kind"] == kind and r["active"] and r["complete"] and r["lang"] == lang]
            def change(rows):
                return 100 * math.fsum(r["weight"] * r["cpu"] for r in rows) / math.fsum(r["weight"] for r in rows)
            shapes = sorted({r["shape"] for r in subset})
            drops = {s: change([r for r in subset if r["shape"] != s]) for s in shapes}
            effects = {s: change([r for r in subset if r["shape"] == s]) for s in shapes}
            yield dict(worker=table[0]["worker"], mode=kind, lang=lang, n=len(shapes), both=change(subset),
                       smallest_effect=min(effects.values()), largest_effect=max(effects.values()),
                       omit_low=min(drops.values()), omit_high=max(drops.values()), worst_omitted=max(drops,key=drops.get))


def outside(tag):
    # These panels are absent from the fixed 3,096-cell weights. Use the same historical A/A
    # files on both candidates, separately from the main sample. Books and vocab share windows.
    root = HERE / JOBS[tag]
    families = {"software": "held-git held-gtk held-pyo held-jni held-vim",
                "books": "books-de books-es books-fr", "vocab": "vocab-de vocab-es vocab-fr"}
    for family, names in families.items():
        rows = []
        for panel in names.split():
            assert done(root, panel, tag)
            schedule = {}
            control = n.read(root / "runs" / f"{panel}-aa.tsv", plan=schedule)
            data = n.read(root / "runs" / f"{panel}-{tag}.tsv", plan=schedule)
            assert data.keys() == control.keys()
            noise = n.drift(control)
            refs = [HERE / folder / "runs" / f"{panel}-aa.tsv" for folder in ("translation","packets","impacts")]
            baseline = n.fixed_weights(refs, data, schedule)
            for cell, pairs in data.items():
                units, clocks = baseline[cell]
                mode = "batch" if "/batch_" in cell else "single"
                cpu, wall = map(st.median,zip(*pairs))
                rows.append((mode,clocks[0]/units,math.expm1(cpu),math.expm1(wall),n.direction(pairs,noise)))
        for mode in ("single", "batch"):
            group = [r for r in rows if r[0] == mode]
            weight = sum(r[1] for r in group)
            yield dict(worker=tag, family=family, mode=mode, cells=len(group),
                       cpu_pct=100*sum(r[1]*r[2] for r in group)/weight,
                       wall_pct=100*sum(r[1]*r[3] for r in group)/weight,
                       down=sum(r[4] == -1 for r in group), up=sum(r[4] == 1 for r in group))



def summary(table, full):
    for kind in ("single", "batch"):
        for contract in ("all", "complete", "is_match", "find", "find_all", "match_ids"):
            base = [r for r in table if r["kind"] == kind and
                    (contract == "all" or (contract == "complete" and r["complete"]) or r["api"] == contract)]
            groups = defaultdict(list)
            for r in base:
                width, lang, active = r["width"], r["lang"], r["active"]
                tags = ["total", width, "active" if active else "other"]
                if not (lang == "ja" and width == "long"):
                    tags += ["exclude_ja_long"]
                    if active:
                        tags += ["active_no_ja_long"]
                if lang != "ja":
                    tags += ["exclude_ja"]
                if not (lang == "ja" and active):
                    tags += ["exclude_active_ja"]
                if not (lang in ("ja", "zh") and active):
                    tags += ["exclude_active_ja_zh"]
                if width != "short":
                    tags += ["not_short"]
                if r["cjk"]:
                    tags += ["cjk"]
                    if lang != "ja":
                        tags += ["cjk_no_ja"]
                    if active:
                        tags += [lang, lang + "_" + width, lang + "_" + r["shape"][:4], "active_" + width]
                        if lang != "ja":
                            tags += ["active_no_ja"]
                    else:
                        tags += ["cjk_inactive"]
                        if r["prefix"]:
                            tags += ["prefix_short", lang + "_short"]
                        elif width != "short":
                            tags += ["ko_remap"]
                else:
                    tags += ["outside", "outside_" + width]
                for g in tags:
                    groups[g].append(r)
            total = math.fsum(r["weight"] for r in base)
            for g, rows in sorted(groups.items()):
                w = math.fsum(r["weight"] for r in rows)
                def weighted(field):
                    return 100 * math.fsum(r["weight"] * r[field] for r in rows) / w
                delta = weighted("cpu")
                yield dict(worker=rows[0]["worker"], universe="balanced" if full else "cjk", mode=kind, contract=contract,
                           group=g, cells=len(rows), weight_pct=100*w/total, cpu_pct=delta, wall_pct=weighted("wall"),
                           contribution_pp=delta*w/total, geo_cpu_pct=100*math.expm1(st.fmean(r["cpu_log"] for r in rows)),
                           replay_cpu_pct=100*math.fsum(r["weight"]*r["units"]*r["cpu"] for r in rows) /
                                          math.fsum(r["weight"]*r["units"] for r in rows),
                           aa_cpu_pct=weighted("aa"), pair0_pct=weighted("pair0"), pair1_pct=weighted("pair1"),
                           faster=sum(r["cpu"] < 0 for r in rows), cpu_down=sum(r["pair_both_down"] for r in rows),
                           both_down=sum(r["direction"] < 0 for r in rows), both_up=sum(r["direction"] > 0 for r in rows))


def fmt(x):
    return f"{x:+.2f}" if isinstance(x, float) else str(x)


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--reuse", choices=("skip", "cjk", "all"), default="skip")
    ap.add_argument("--reuse-only", action="store_true", help="analyze a newly completed reuse run separately")
    ap.add_argument("--out", type=Path, default=HERE / "impact-results")
    args = ap.parse_args()
    if args.reuse_only:
        assert args.reuse != "skip" and args.out != HERE / "impact-results"
        jobs = []
    else:
        jobs = [("impact13", True), ("batch13", False), ("batchbudget13", False), ("full13", False)]
    args.out.mkdir(parents=True, exist_ok=True)
    if not args.reuse_only:
        write(args.out / "static.tsv", static())
    if args.reuse != "skip":
        jobs.append(("reuse13", args.reuse == "all"))
    details, rows, sensitivity, external = [], [], [], []
    for tag, full in jobs:
        data = sample(tag, weights if full else CJK)
        details.extend(data)
        rows.extend(summary(data, full))
        sensitivity.extend(by_dictionary(data))
        if full and (tag == "impact13" or all(done(HERE / JOBS[tag], k.stem, tag)
                                             for k in (HERE / JOBS[tag] / "plans").glob("*.txt")
                                             if k.stem.startswith(("held-", "books-", "vocab-")))):
            external.extend(outside(tag))
    write(args.out / "leave-one.tsv", sensitivity)
    if external:
        write(args.out / "outside.tsv", external)
    write(args.out / "cells.tsv", details)
    # A separate CPU-only check keeps regressions visible even when wall drift is large.
    write(args.out / "cpu-up.tsv", [c for c in details if all(c[p] > c["aa_cpu_floor"] for p in ("pair0","pair1"))])
    write(args.out / "summary.tsv", rows)
    # Express each subset against the full frozen 1548-cell or contract-specific denominator,
    # including trials restricted to an already completed CJK panel.
    full_weight = Counter()
    for group in weights.values():
        for cell, wt in group.items():
            method = cell.split("/")[-1]
            mode = "batch" if method.startswith("batch_") else "single"
            api = method.removeprefix("batch_").removesuffix("_into")
            for key in ["all", api] + (["complete"] if api in ("find_all","match_ids") else []):
                full_weight[mode, key] += float(wt["ns"])
    attribution = []
    for r in rows:
        if r["group"] not in ("ja","zh","ko","active","active_no_ja","active_no_ja_long","ja_long",
                              "zh_long","ja_medium","zh_medium","cjk_inactive","other","total"):
            continue
        mode, contract = r["mode"],r["contract"]
        denominator = full_weight[mode, contract]
        if r["universe"] == "cjk":
            denominator_seen = math.fsum(c["weight"] for c in details if c["worker"] == r["worker"] and
                c["kind"] == mode and (contract == "all" or c["api"] == contract or contract=="complete" and c["complete"]))
        else:
            denominator_seen = denominator
        attribution.append(dict(worker=r["worker"], mode=mode, contract=contract, group=r["group"],
                                universe=r["universe"], cells=r["cells"], cpu_pct=r["cpu_pct"],
                                balanced_pp=r["contribution_pp"]*denominator_seen/denominator))
    write(args.out / "attribution.tsv", attribution)
    print("worker universe mode contract group cells weight_pct cpu_pct wall_pct contribution_pp AA_pct pair0 pair1 faster cpu_down both_down both_up")
    for r in rows:
        if r["contract"] == "all" and r["group"] in ("total", "active", "ja", "zh", "ko", "active_no_ja", "other"):
            print(*(fmt(r[k]) for k in "worker universe mode contract group cells weight_pct cpu_pct wall_pct contribution_pp aa_cpu_pct pair0_pct pair1_pct faster cpu_down both_down both_up".split()))
