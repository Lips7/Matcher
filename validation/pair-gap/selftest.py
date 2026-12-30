"""Offline only. Build immutable sample TSVs with invented values and replay them."""
import json
import math
import tempfile
from itertools import combinations
from pathlib import Path

from kit import SIDES, api_order, config, fixtures, need, order, record, save, validate
from report import contrast, costs, report


def rejects(fn):
    try:
        fn()
    except ValueError:
        return
    raise AssertionError("invalid fixture unexpectedly accepted")


def fake_rows(r, cfg):
    rows = []
    for api in api_order(r, cfg):
        for pair in range(cfg["pairs"]):
            # Two calibration steps. Fastest sweep reaches exactly 3 ms on the second.
            for step, n, clocks in ((-1, 1, 300_000), (-2, 10, 3_000_000)):
                for slot, side in enumerate(order(r["fixture"], api, pair, 0)):
                    rows.append(record(r, api, pair, step, slot, side, n, clocks, clocks))
            for block in range(cfg["blocks"]):
                seq = order(r["fixture"], api, pair, block)
                for slot, side in enumerate(seq + seq[::-1]):
                    prog, mode, _ = side
                    ns = 120 if prog == "batchbudget13" else 80 if prog == "batch13" and mode == "batch" else 100
                    # Linear drift across slots cancels in the mirror.
                    clocks = ns * 10 * int(r["docs"]) + (slot * 2 - 23)
                    rows.append(record(r, api, pair, block, slot, side, 10, clocks, 2 * clocks))
    return rows


def test():
    cfg = config([0, 2], "screen", "complete", 2, 2, 3)
    selected = fixtures(cfg)
    need(len(selected) == 29, "screen")
    for name, r in selected.items():
        if r["width"] == "short":
            need(r["cpu"] == selected[name.replace("-short-", "-medium-")]["cpu"], "unpaired widths")
        for api in api_order(r, cfg):
            a = order(name, api, 0, 0)
            need(a == order(name, api, 0, 1)[::-1] == order(name, api, 1, 0)[::-1], "order reversal")
            for left, right in combinations(SIDES, 2):
                seq = [s for s in a + a[::-1] if s in (left, right)]
                need(len(seq) == 4 and seq == seq[::-1] and seq[0] != seq[1], "mirror")
    r = next(iter(selected.values()))
    raw = fake_rows(r, cfg)
    validate(r, raw, cfg)
    for key in raw[-1]:
        wrong = 0 if key.endswith("_ns") else "999" if key in ("proof", "cpu", "chunk") else "wrong"
        rejects(lambda: validate(r, raw[:-1] + [dict(raw[-1], **{key: wrong})], cfg))
    rejects(lambda: validate(r, raw[:-1], cfg))
    rejects(lambda: validate(r, raw[::-1], cfg))
    rejects(lambda: validate(r, raw + [raw[-1]], cfg))
    changed = [dict(row) for row in raw[-24:]]
    for row in changed:
        if row["worker"] == "batch13" and row["mode"] == "rows" and row["replica"] == 1:
            row["cpu_ns"] *= 2
    block = costs(changed, "cpu")
    diff = contrast(block["views11"], block["batch13"])
    need(math.isclose(diff["aa_row_log"], math.log(2)) and abs(diff["aa_batch_log"]) < 1e-12, "A/A")
    with tempfile.TemporaryDirectory() as tmp:
        out = Path(tmp)
        (out / "config.json").write_text(json.dumps(cfg))
        (out / "raw").mkdir()
        for row in selected.values():
            save(out, row, cfg, fake_rows(row, cfg))
        results = report(out, False)
        for s in results:
            if s["base"] == "views11":
                only = s["candidate"] == "batch13"
                for k, v in (("relative_pct", -20 if only else 0), ("unit_pct", -20 if only else 0),
                             ("batch_pct", -20 if only else 20), ("row_pct", 0 if only else 20),
                             ("diff_ns", (-20 if only else 0) * (2 if s["clock"] == "wall" else 1))):
                    need(math.isclose(s[k], v, abs_tol=1e-10), (k, s[k], v))
                need(s["both_lower"] == (s["cells"] if only else 0), "direction")
        previous = (out / "summary.tsv").read_bytes()
        report(out, False)
        need((out / "summary.tsv").read_bytes() == previous, "replay")
        with (out / "raw" / r["fixture"] / "samples.tsv").open("a") as f:
            f.write("corrupt\n")
        rejects(lambda: report(out, False))
    print("offline synthetic replay and malformed-input checks passed")


if __name__ == "__main__":
    test()
