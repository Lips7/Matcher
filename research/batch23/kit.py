"""Crossed, mirrored rows/batch and A/A blocks for three frozen executables."""
import argparse
import itertools
import json
import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack
from pathlib import Path

from plan import BIN, CHUNK, COMPLETE, CONTROLS, HERE, ONGOING, PERF, SCRATCH, need, read_tsv, sha, stable, tsv

PROGRAMS = tuple(BIN)
SIDES = tuple(itertools.product(PROGRAMS, ("rows", "batch"), (0, 1)))
APIS = {"complete": COMPLETE, "controls": CONTROLS, "all": COMPLETE + CONTROLS}
LOCKS = ONGOING / "verified"


def inputs(live):
    pins = {}
    for line in (HERE / "inputs.sha256").read_text().splitlines():
        digest, path = line.split("  ", 1)
        p = Path(path)
        if live:
            need(sha(p) == digest, f"input changed {p}")
        pins[p] = digest
    return {k: pins[v] for k, v in BIN.items()}


def config(cpus, scope, apis, pairs, blocks, ms):
    need(1 <= len(cpus) <= 2 and len(cpus) == len(set(cpus)) and min(cpus) >= 0, "choose 1 or 2 CPUs")
    need(pairs >= 2 and blocks >= 2 and blocks % 2 == 0 and ms > 0, "need >=2 pairs, even blocks >=2, ms >0")
    need(scope in ("screen", "all") and apis in APIS, "scope or api set")
    return dict(cpus=cpus, scope=scope, apis=apis, pairs=pairs, blocks=blocks, ms=ms,
                worker_sha=inputs(False), kit_sha=sha(HERE / "SHA256SUMS"))


def check_kit():
    for line in (HERE / "SHA256SUMS").read_text().splitlines():
        digest, path = line.split("  ", 1)
        need(sha(HERE / path) == digest, f"kit changed {path}")


def settings(out):
    cfg = json.loads((out / "config.json").read_text())
    need(cfg == config(*(cfg[k] for k in ("cpus", "scope", "apis", "pairs", "blocks", "ms"))), "config mismatch")
    return cfg


def fixtures(cfg):
    rows = list(read_tsv(HERE / "plan.tsv"))
    cpus = cfg["cpus"]
    # Stable across scope. Paired widths stay on the same CPU.
    dictionaries = sorted({r["rules_sha"] for r in rows}, key=stable)
    lanes = {d: cpus[i % len(cpus)] for i, d in enumerate(dictionaries)}
    return {r["fixture"]: dict(r, cpu=lanes[r["rules_sha"]]) for r in rows
            if cfg["scope"] == "all" or int(r["screen"])}


def api_order(r, cfg):
    methods = APIS[cfg["apis"]]
    return methods[::-1] if int(stable(r["fixture"]), 16) % 2 else methods


def order(name, api, pair, block):
    """Reverse consecutive blocks. Every combination projects to ABBA or BAAB."""
    seed = int(stable(name + "/" + api), 16)
    start = (seed + pair // 2 + block // 2) % len(PROGRAMS)
    programs = PROGRAMS[start:] + PROGRAMS[:start]
    sides = [(p, mode, j) for p in programs for mode in ("rows", "batch") for j in (0, 1)]
    if (seed // 3 + pair + block) % 2:
        sides.reverse()
    return sides


def selector(api, mode):
    return f"{api}@{mode}:{CHUNK}"


def record(r, api, pair, block, slot, side, passes, cpu, wall):
    program, mode, replica = side
    return dict(fixture=r["fixture"], api=api, cpu=r["cpu"], chunk=CHUNK, pair=pair, block=block, slot=slot,
                worker=program, mode=mode, replica=replica, selector=selector(api, mode),
                passes=passes, units_per_pass=r["docs"], proof=r["proof"], cpu_ns=cpu, wall_ns=wall)


def validate(r, rows, cfg):
    """Validate every slot including calibration and reconstruct the chosen common passes."""
    seq = iter(rows)
    name = r["fixture"]
    target = cfg["ms"] * 1_000_000

    def visit(block, slot, side):
        row = next(seq, None)
        where = (name, api, pair, block, slot, side)
        need(row is not None, ("missing slot", where))
        cpu, wall = int(row["cpu_ns"]), int(row["wall_ns"])
        need(cpu > 0 and wall > 0, ("clock", where))
        expected = record(r, api, pair, block, slot, side, passes, cpu, wall)
        need({k: str(v) for k, v in row.items()} == {k: str(v) for k, v in expected.items()}, ("metadata", where))
        return cpu

    for api in api_order(r, cfg):
        for pair in range(cfg["pairs"]):
            passes, step = 1, -1
            while True:
                launch = order(name, api, pair, 0)
                fastest = min(visit(step, i, s) for i, s in enumerate(launch))
                if fastest >= target // 2:
                    passes = max(1, round(passes * target / fastest))
                    break
                passes *= min(128, max(2, target // max(1, fastest)))
                step -= 1
            for block in range(cfg["blocks"]):
                sides = order(name, api, pair, block)
                for slot, side in enumerate(sides + sides[::-1]):
                    visit(block, slot, side)
    need(next(seq, None) is None, "extra slots " + name)


def collect(r, api, pair, cfg):
    # Native helper imported only in the locked run subprocess.
    import native_pair
    name = r["fixture"]
    rows, workers = [], {}
    with ExitStack() as stack:
        for side in order(name, api, pair, 0):
            worker, mode, _ = side
            query = selector(api, mode)
            sample, child = stack.enter_context(native_pair.worker(BIN[worker], "external/" + name, query))
            need(os.sched_getaffinity(child.pid) == {r["cpu"]}, "worker affinity")
            workers[side] = sample, child

        def warm(side, slot):
            step = 0

            def run(passes):
                nonlocal step
                step -= 1
                times = workers[side][0](passes)
                rows.append(record(r, api, pair, step, slot, side, passes, *times))
                return times

            return run, workers[side][1]

        passes = native_pair.calibrate([warm(s, i) for i, s in enumerate(workers)], cfg["ms"] * 1_000_000)
        for block in range(cfg["blocks"]):
            sides = order(name, api, pair, block)
            for slot, side in enumerate(sides + sides[::-1]):
                times = workers[side][0](passes)
                rows.append(record(r, api, pair, block, slot, side, passes, *times))
        for side, (_, child) in workers.items():
            need(os.sched_getaffinity(child.pid) == {r["cpu"]}, "worker moved")
            output, _ = child.communicate("0\n")
            need(child.returncode == 0 and output.split() == [r["docs"], r["proof"]],
                 ("wrong result or work", name, api, side, output))
    return rows


def load(out, r, cfg):
    raw = out / "raw" / r["fixture"]
    path = raw / "samples.tsv"
    need(sha(path) == (raw / "digest").read_text().strip(), f"raw hash {path}")
    rows = list(read_tsv(path))
    validate(r, rows, cfg)
    return rows


def save(out, r, cfg, rows):
    validate(r, rows, cfg)
    with tempfile.TemporaryDirectory(dir=out) as tmp:
        data = Path(tmp) / "new"
        data.mkdir()
        path = data / "samples.tsv"
        path.write_text(tsv(rows))
        (data / "digest").write_text(sha(path) + "\n")
        data.rename(out / "raw" / r["fixture"])


def panel(out, fixture, cfg):
    r = fixtures(cfg)[fixture]
    # Entered only via the flock command below. Refuse accidental direct calls.
    import fcntl
    with (LOCKS / f"cpu-{r['cpu']}.lock").open("a") as test:
        try:
            fcntl.flock(test, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            pass
        else:
            raise RuntimeError("missing CPU lock")
    if (out / "raw" / fixture).exists():
        load(out, r, cfg)
        return
    os.sched_setaffinity(0, {r["cpu"]})
    os.environ.update(MATCHER_BENCH_DATA=str(SCRATCH / r["data"]))
    os.environ.pop("MATCHER_EXTERNAL_REPORT", None)
    sys.path.insert(0, str(PERF))
    rows = []
    for api in api_order(r, cfg):
        for pair in range(cfg["pairs"]):
            rows.extend(collect(r, api, pair, cfg))
    save(out, r, cfg, rows)
    print(f"cpu={r['cpu']} {fixture} ok", flush=True)


def run(out, cfg):
    need(set(cfg["cpus"]) <= os.sched_getaffinity(0), "CPU unavailable")
    out.mkdir(exist_ok=True, parents=True)
    if not (out / "config.json").exists():
        need(not list(out.iterdir()), "new output must be empty")
        with (out / "config.json").open("x") as f:
            json.dump(cfg, f, indent=2, sort_keys=True)
    need(settings(out) == cfg, "different run in target directory")
    (out / "raw").mkdir(exist_ok=True)
    rows = fixtures(cfg)

    def lane(cpu):
        import fcntl
        todo = [name for name,r in rows.items() if r["cpu"] == cpu]
        for start in range(0, len(todo), 16):
            with (LOCKS / f"cpu-{cpu}.lock").open("a") as lock:
                fcntl.flock(lock, fcntl.LOCK_EX)
                for name in todo[start:start+16]:
                    if (out / "raw" / name).exists():
                        load(out,rows[name],cfg)
                    else:
                        subprocess.run([sys.executable,"-B",str(HERE/"kit.py"),"_panel",str(out),name],check=True)

    with ThreadPoolExecutor(max_workers=len(cfg["cpus"])) as pool:
        list(pool.map(lane, cfg["cpus"]))
    inputs(True)
    check_kit()
    need(set(p.name for p in (out / "raw").iterdir()) == rows.keys(), "raw coverage mismatch")
    for r in rows.values():
        load(out, r, cfg)
    print("complete and verified", out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="cmd", required=True)
    for operation in ("check", "run"):
        p = commands.add_parser(operation)
        p.add_argument("--cpus", default="2")
        p.add_argument("--scope", choices=("screen", "all"), default="all")
        p.add_argument("--apis", choices=APIS, default="complete")
        p.add_argument("--pairs", type=int, default=2)
        p.add_argument("--blocks", type=int, default=4)
        p.add_argument("--ms", type=int, default=3)
        if operation == "run":
            p.add_argument("--out", type=Path, required=True)
    internal = commands.add_parser("_panel")
    internal.add_argument("out", type=Path)
    internal.add_argument("fixture")
    args = parser.parse_args()
    check_kit()
    if args.cmd == "_panel":
        panel(args.out, args.fixture, settings(args.out))
    else:
        inputs(True)
        cpus = list(map(int, args.cpus.split(",")))
        cfg = config(cpus, args.scope, args.apis, args.pairs, args.blocks, args.ms)
        rows = fixtures(cfg)
        n = len(rows) * len(APIS[args.apis])
        print(f"{len(rows)} fixtures, {n} APIs x fixtures, {24 * n * args.pairs * args.blocks} clocks + calibration")
        for cpu in cpus:
            print(f"flock {LOCKS}/cpu-{cpu}.lock", sum(r["cpu"] == cpu for r in rows.values()), "fixtures")
        if args.cmd == "run":
            run(args.out.resolve(), cfg)
