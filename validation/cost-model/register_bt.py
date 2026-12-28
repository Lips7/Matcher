"""Audit register-only BT instructions in the x86-64 mixed-window scan.

Requires GNU nm and objdump. Supply the base suite, final suite and results
directory from cost_model.py. MATCHER_BENCH_DATA must point to prepared data.
"""
import csv
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from cost_model import EVENTS, KEY, OPTIONS, check, decode, write

SYMBOL = "matcher_rs::query::literals::plain::scan_windows"
TARGET = ("corpus-dev", "mixed-medium-literal-2048", "find_all_into")


def registers(binary):
    symbols = subprocess.check_output(["nm", "-SC", binary], text=True)
    matches = [ln.split() for ln in symbols.splitlines() if ln.endswith(" " + SYMBOL)]
    check(len(matches) == 1, f"Expected one {SYMBOL} in {binary}")
    start, size = [int(x, 16) for x in matches[0][:2]]
    disassembly = subprocess.check_output([
        "objdump", "-d", "-M", "intel", "--no-show-raw-insn",
        f"--start-address={start}", f"--stop-address={start + size}", binary,
    ], text=True)
    tests = {}
    for m in re.finditer(r"^\s*([0-9a-f]+):\s+bt\s+(\w+),(\w+)$", disassembly, re.M):
        tests[int(m[1], 16)] = f"bt {m[2]},{m[3]}"
    check(tests, f"No register BT found in {SYMBOL}")
    return tests


def detail(binary, side, row):
    tests = registers(binary)
    env = dict(os.environ, MATCHER_BENCH_QUERY=TARGET[2])
    env.pop("MATCHER_BENCH_SAMPLE_MS", None)
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp) / "events"
        run = subprocess.run([
            "valgrind", *OPTIONS, "--dump-instr=yes", "--compress-pos=no",
            f"--callgrind-out-file={base}", binary, "--fixed-work", "--focus", *TARGET[:2],
        ], capture_output=True, text=True, env=env)
        check(run.returncode == 0, run.stderr)
        src = csv.DictReader(run.stdout.splitlines(), delimiter="\t")
        check(list(src) == [{k: row[k] for k in KEY}], "Different work or proof")
        decode(base, 2, termination=True)
        check(len(list(Path(tmp).glob("events.*"))) == 1, "Extra windows")
        path = Path(tmp) / "events.1"
        full = decode(path, 1)
        for field in ("Ir", "Dr", "Dw"):
            check(full[field] == int(row[side + "_" + field]), f"{field} differs from suite run")
        lines = path.read_text().splitlines()
    objects = {}
    current = None
    counts = {pc: [0] * len(EVENTS) for pc in tests}
    total = [0] * len(EVENTS)
    for i, ln in enumerate(lines):
        m = re.match(r"^(c?ob)=\((\d+)\)(?: (.+))?$", ln)
        if m:
            if m[3]:
                objects[m[2]] = m[3]
            if m[1] == "ob":
                current = objects[m[2]]
            continue
        if not ln.startswith("0x") or lines[i - 1].startswith("calls="):
            continue
        pc, _, *fields = ln.split()
        pc = int(pc, 16)
        for j, value in enumerate(fields):
            total[j] += int(value)
            if pc in counts and current == str(binary):
                counts[pc][j] += int(value)
    check(total == list(full.values()), "Self costs do not match the full window")
    for pc, values in counts.items():
        if values[0]:
            yield {"side": side, "pc": hex(pc), "operation": tests[pc],
                   **dict(zip(EVENTS, values))}


if __name__ == "__main__":
    base, final, out = [Path(x).resolve() for x in sys.argv[1:]]
    with (out / "events.tsv").open() as src:
        rows = [r for r in csv.DictReader(src, delimiter="\t")
                if tuple(r[k] for k in KEY[:3]) == TARGET]
    check(len(rows) == 1, TARGET)
    records = [*detail(base, "base", rows[0]), *detail(final, "final", rows[0])]
    write(out / "register_bt.tsv", records)
