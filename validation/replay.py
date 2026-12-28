#!/usr/bin/env python3
"""Replay flow native, Callgrind, allocation, and external-kit checks."""
import argparse
import os
import shlex
import subprocess
import sys
from pathlib import Path

FLOW = Path(__file__).resolve().parent
MATCHER = Path(os.environ.get("MATCHER_ROOT", FLOW.parent)).resolve()
PERF = MATCHER / "scripts/perf"


def run(command, dry_run):
    print(shlex.join(map(str, command)))
    if not dry_run:
        subprocess.run(command, check=True)


def parser_for_native(sub):
    p = sub.add_parser("native", help="run one planned paired native panel")
    p.add_argument("base", type=Path)
    p.add_argument("candidate", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--panel", choices=("batch", "singles", "shapes", "fresh", "paths"))
    p.add_argument("--plan", type=Path, help="plan file; defaults to plans/PANEL.txt")
    p.add_argument("--cpu", type=int, required=True)
    p.add_argument("--pairs", type=int, default=2)
    p.add_argument("--blocks", type=int, default=4)
    p.add_argument("--ms", type=int, default=5)
    p.add_argument("--dry-run", action="store_true")
    return p


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    parser_for_native(sub)
    ir = sub.add_parser("ir", help="collect simulated instruction counts")
    ir.add_argument("suite", type=Path)
    ir.add_argument("output_dir", type=Path)
    ir.add_argument("--focus", choices=("corpus-dev", "matrix", "decisions", "mixed-rules", "batch", "varied"))
    ir.add_argument("--holdout", action="store_true")
    ir.add_argument("--dry-run", action="store_true")
    memory = sub.add_parser("memory", help="compare allocation behavior on hot cells")
    memory.add_argument("baseline", type=Path)
    memory.add_argument("candidate", type=Path)
    memory.add_argument("output", type=Path)
    memory.add_argument("--dry-run", action="store_true")
    kit = sub.add_parser("kit-prepare", help="prepare the external data kit in a work directory")
    kit.add_argument("work_dir", type=Path)
    kit.add_argument("--dry-run", action="store_true")
    verify = sub.add_parser("kit-verify", help="check external fixture signatures using one profile executable")
    verify.add_argument("profile", type=Path)
    verify.add_argument("work_dir", type=Path, help="kit work root created by kit-prepare")
    verify.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()

    if args.action == "native":
        plan = args.plan
        if plan is None:
            if not args.panel or args.panel == "paths":
                parser.error("native paths require --plan (use paths-control.txt or paths.txt)")
            plan = FLOW / "plans" / f"{args.panel}.txt"
        elif not plan.is_absolute():
            plan = (FLOW / plan).resolve()
        if not plan.is_file():
            parser.error(f"plan not found: {plan}")
        output = args.output.resolve()
        if output.exists() and not args.dry_run:
            parser.error(f"output exists; choose a new path: {output}")
        cells = [line.strip() for line in plan.read_text().splitlines() if line.strip()]
        if not cells:
            parser.error(f"empty plan: {plan}")
        command = [sys.executable, PERF / "native_pair.py", args.base.resolve(), args.candidate.resolve(), output,
                   "--cpu", args.cpu, "--pairs", args.pairs, "--blocks", args.blocks, "--ms", args.ms, *cells]
        run(command, args.dry_run)
    elif args.action == "ir":
        command = [sys.executable, PERF / "panel_ir.py", args.suite.resolve(), args.output_dir.resolve()]
        if args.focus:
            command += ["--focus", args.focus]
        if args.holdout:
            command.append("--holdout")
        run(command, args.dry_run)
    elif args.action == "memory":
        command = [sys.executable, FLOW / "memory-log/compare.py", args.baseline.resolve(), args.candidate.resolve(),
                   FLOW / "buffers-log/hot.txt", args.output.resolve()]
        run(command, args.dry_run)
    elif args.action == "kit-prepare":
        command = [sys.executable, FLOW / "kit/prepare.py", args.work_dir.resolve()]
        run(command, args.dry_run)
    else:
        work = args.work_dir.resolve()
        command = [sys.executable, FLOW / "kit/verify.py", args.profile.resolve()]
        print(f"MATCHER_BENCH_DATA={work / 'data'} " + shlex.join(map(str, command)))
        if not args.dry_run:
            subprocess.run(command, check=True, env={**os.environ, "MATCHER_BENCH_DATA": str(work / "data")})


if __name__ == "__main__":
    main()
