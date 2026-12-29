"""Rebuild and time one archived variant, starting in the Matcher checkout."""
import argparse
import json
import os
from pathlib import Path
import shutil
from subprocess import run

root = Path(__file__).resolve().parent
repo = Path.cwd()
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("panel")
parser.add_argument("label", choices=["barrier","prefix","both","pair","short"])
parser.add_argument("data", type=Path, help="directory containing external/index.tsv")
parser.add_argument("work", type=Path, help="new local output directory")
parser.add_argument("--cpu", type=int, default=min(os.sched_getaffinity(0)))
parser.add_argument("--limit", type=int)
args = parser.parse_args()
os.sched_setaffinity(0, {args.cpu})
data = args.data.resolve()
if not args.panel.startswith("core-") and not (data / "external/index.tsv").is_file():
    parser.error("expected external/index.tsv under data")
work = args.work.resolve()
work.mkdir(parents=True)
tree = work / "tree"
plan = (root / "plans" / f"{args.panel}.txt").read_text().splitlines()[:args.limit]
env = dict(os.environ, MATCHER_BENCH_DATA=str(data), CARGO_BUILD_JOBS="1",
           CARGO_TARGET_DIR=str(work / "target"), CARGO_INCREMENTAL="0")


def command(*cmd):
    run(cmd, cwd=tree, env=env, check=True)


def build(label):
    output = work / label
    with (work / f"{label}.json").open("w") as log:
        run(["cargo", "build", "--locked", "--profile", "bench", "-p", "matcher_rs",
             "--bench", "profile", "--message-format=json-render-diagnostics"],
            cwd=tree, env=env, check=True, stdout=log)
    files = (json.loads(s) for s in (work / f"{label}.json").read_text().splitlines())
    exe = next(r["executable"] for r in files if r.get("executable")
               and r["target"]["name"] == "profile" and not r["fresh"])
    shutil.copy2(exe, output)
    return output


run(["git", "worktree", "add", "--detach", tree, "e5f9782"], cwd=repo, check=True)
try:
    command("git", "apply", root / "patches/extended.patch")
    base = build("baseline")
    command("git", "apply", root / "patches" / f"{args.label}.patch")
    variant = build(args.label)
    for label, compare in [("aa", base), (args.label, variant)]:
        command("python3", "-B", "scripts/perf/native_pair.py", base, compare,
                work / f"{label}.tsv", "--cpu", str(args.cpu), "--pairs", "3" if args.panel.endswith("-check") else "2",
                "--blocks", "4", "--ms", "5" if args.panel.endswith("-check") else "3", *plan)
    command("python3", "-B", "scripts/perf/native_report.py",
            work / f"{args.label}.tsv", "--control", work / "aa.tsv")
finally:
    run(["git", "worktree", "remove", "--force", tree], cwd=repo, check=True)
