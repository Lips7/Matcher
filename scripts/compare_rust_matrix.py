"""Run the independent Rust core and frozen v1 baseline in alternating pairs."""

from __future__ import annotations

import argparse
import csv
import io
import json
from pathlib import Path
import platform
import random
import statistics
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
BASELINE_COMMIT = "57cbd7e"


def command(*argv: str, cwd: Path = ROOT) -> str:
    return subprocess.run(argv, cwd=cwd, check=True, stdout=subprocess.PIPE, text=True).stdout


def cargo_binary(target_name: str, *args: str, cwd: Path = ROOT) -> Path:
    events = command("cargo", *args, "--message-format=json", cwd=cwd)
    for line in events.splitlines():
        event = json.loads(line)
        if (
            event.get("reason") == "compiler-artifact"
            and event["target"]["name"] == target_name
            and event.get("executable")
        ):
            return Path(event["executable"])
    raise RuntimeError(f"Cargo did not build {target_name}")


def parse_result(output: str) -> dict[str, float]:
    return {
        f"{row['case']}/{row['query']}": float(row["median_ns"])
        for row in csv.DictReader(io.StringIO(output), delimiter="\t")
    }


def relative_interval(pairs: list[float]) -> list[float]:
    rng = random.Random(20201205)
    samples = sorted(
        statistics.median(rng.choices(pairs, k=len(pairs))) for _ in range(20_000)
    )
    return [samples[499], samples[19499]]


def collect(args: argparse.Namespace) -> None:
    baseline = args.baseline.resolve()
    commit = command("git", "rev-parse", "HEAD", cwd=baseline).strip()
    if not commit.startswith(BASELINE_COMMIT):
        raise SystemExit(f"baseline needs {BASELINE_COMMIT}, found {commit}")
    if command("git", "status", "--porcelain", "--untracked-files=no", cwd=baseline):
        raise SystemExit("baseline has tracked changes")
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)

    candidate = cargo_binary("matrix", "bench", "-p", "matcher_rs", "--bench", "matrix", "--no-run")
    with tempfile.TemporaryDirectory(prefix="matcher-v1-matrix-") as directory:
        adapter = Path(directory)
        (adapter / "Cargo.toml").write_text(
            "[workspace]\n[package]\nname = \"matcher-v1-matrix\"\nversion = \"0.0.0\"\n"
            "edition = \"2024\"\n[dependencies]\n"
            f"matcher_rs = {{ path = {json.dumps(str(baseline / 'matcher_rs'))} }}\n"
            "[[bin]]\nname = \"v1-matrix\"\n"
            f"path = {json.dumps(str(ROOT / 'scripts/v1_matrix.rs'))}\n"
            "[profile.release]\nlto = \"thin\"\ncodegen-units = 1\n",
            encoding="utf-8",
        )
        legacy = cargo_binary("v1-matrix", "build", "--release", cwd=adapter)
        metadata = {
            "baseline": commit,
            "candidate": command("git", "rev-parse", "HEAD").strip(),
            "candidate_status": command("git", "status", "--porcelain", "--untracked-files=normal"),
            "rustc": command("rustc", "--version").strip(),
            "hardware": platform.processor(),
            "platform": platform.platform(),
            "filters": args.filters,
            "rounds": args.rounds,
        }
        (out / "metadata.json").write_text(json.dumps(metadata, indent=2), encoding="utf-8")

        observed: dict[str, list[list[float]]] = {}
        for pair in range(1, args.rounds + 1):
            order = [("v1", legacy), ("v2", candidate)]
            if pair % 2 == 0:
                order.reverse()
            data = {}
            for label, binary in order:
                print(f"{pair}/{args.rounds} {label}", flush=True)
                raw = command(str(binary), *args.filters)
                (out / f"{pair:02d}-{label}.tsv").write_text(raw, encoding="utf-8")
                data[label] = parse_result(raw)
            if not data["v1"] or not data["v1"].keys() <= data["v2"].keys():
                raise RuntimeError("baseline rows are missing from the candidate")
            for case, v1 in data["v1"].items():
                observed.setdefault(case, []).append([v1, data["v2"][case]])

    summary = {}
    for case, measurements in sorted(observed.items()):
        ratios = [v2 / v1 for v1, v2 in measurements]
        summary[case] = {
            "v1_median_ns": statistics.median(v1 for v1, _ in measurements),
            "v2_median_ns": statistics.median(v2 for _, v2 in measurements),
            "paired_ratio_median": statistics.median(ratios),
            "paired_ratio_interval95": relative_interval(ratios) if len(ratios) >= 5 else None,
        }
    (out / "summary.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, required=True, help="clean v1 checkout")
    parser.add_argument("--output", type=Path, required=True, help="new directory for raw timings")
    parser.add_argument("--rounds", type=int, choices=range(1, 11), default=3)
    parser.add_argument("filters", nargs="*", help="optional case-name substrings")
    collect(parser.parse_args())
