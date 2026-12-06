"""Run the independent Rust core and frozen v1 baseline in alternating pairs."""

from __future__ import annotations

import argparse
import csv
import io
import json
import os
from pathlib import Path
import platform
import random
import statistics
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
BASELINE_COMMIT = "57cbd7e"
PLANS = (
    "auto", "nfa", "dfa", "byte-daac", "char-daac", "shared", "interned",
    "literal-proof", "adaptive-proof", "sparse-state", "adaptive-state",
    "combined", "literal-plan", "combined-literal", "position-prefix",
    "position-single", "position-resume", "default", "fixed",
)


def command(*argv: str, cwd: Path = ROOT) -> str:
    return subprocess.run(argv, cwd=cwd, check=True, stdout=subprocess.PIPE, text=True).stdout


def selected_toolchain() -> str:
    return os.environ.get("RUSTUP_TOOLCHAIN") or command(
        "rustup", "show", "active-toolchain", cwd=ROOT
    ).split()[0]


def cargo_binary(toolchain: str, target_name: str, *args: str, cwd: Path = ROOT) -> Path:
    events = command("cargo", f"+{toolchain}", *args, "--message-format=json", cwd=cwd)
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
        if row["query"] not in ("proof", "rule-set")
    }


def parse_markers(output: str, marker: str) -> dict[str, str]:
    return {
        row["case"]: row["min_ns"]
        for row in csv.DictReader(io.StringIO(output), delimiter="\t")
        if row["query"] == marker
    }


def relative_interval(pairs: list[float]) -> list[float]:
    rng = random.Random(20201205)
    samples = sorted(
        statistics.median(rng.choices(pairs, k=len(pairs))) for _ in range(20_000)
    )
    return [samples[499], samples[19499]]


def collect(args: argparse.Namespace) -> None:
    toolchain = selected_toolchain()
    baseline = args.baseline.resolve()
    commit = command("git", "rev-parse", "HEAD", cwd=baseline).strip()
    if not commit.startswith(BASELINE_COMMIT):
        raise SystemExit(f"baseline needs {BASELINE_COMMIT}, found {commit}")
    if command("git", "status", "--porcelain", "--untracked-files=no", cwd=baseline):
        raise SystemExit("baseline has tracked changes")
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)

    features = ("--features", "_bench") if args.candidate_plan else ()
    candidate = cargo_binary(
        toolchain, "matrix", "bench", "-p", "matcher_rs", "--bench", "matrix", "--no-run", *features
    )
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
        legacy = cargo_binary(toolchain, "v1-matrix", "build", "--release", cwd=adapter)
        metadata = {
            "baseline": commit,
            "candidate_plan": args.candidate_plan,
            "candidate": command("git", "rev-parse", "HEAD").strip(),
            "candidate_status": command("git", "status", "--porcelain", "--untracked-files=normal"),
            "toolchain": toolchain,
            "rustc": command("rustc", f"+{toolchain}", "--version").strip(),
            "backend": "LLVM (Cargo default)",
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
            rule_sets = {}
            for label, binary in order:
                print(f"{pair}/{args.rounds} {label}", flush=True)
                if label == "v2" and args.candidate_plan:
                    raw = run_plan(binary, args.filters, args.candidate_plan)
                else:
                    raw = command(str(binary), *args.filters)
                (out / f"{pair:02d}-{label}.tsv").write_text(raw, encoding="utf-8")
                data[label] = parse_result(raw)
                rule_sets[label] = parse_markers(raw, "rule-set")
            if not data["v1"] or not data["v1"].keys() <= data["v2"].keys():
                raise RuntimeError("baseline rows are missing from the candidate")
            expected_cases = {row.split("/", 1)[0] for row in data["v1"]}
            if expected_cases != rule_sets["v1"].keys():
                raise RuntimeError("baseline result fingerprints are missing")
            different = sorted(case for case, signature in rule_sets["v1"].items()
                               if rule_sets["v2"].get(case) != signature)
            if different:
                raise RuntimeError(f"v2 changes results for {', '.join(different)}")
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


def run_plan(binary: Path, filters: list[str], plan: str) -> str:
    env: dict[str, str] = dict(os.environ)
    env["MATCHER_SEARCH_PLAN"] = plan
    env.pop("MATCHER_DIRECT_EVIDENCE", None)
    return subprocess.run(
        [str(binary), *filters], cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True, env=env
    ).stdout


def collect_plans(args: argparse.Namespace) -> None:
    toolchain = selected_toolchain()
    out = args.output.resolve()
    plans = ["auto", *dict.fromkeys(plan for plan in args.plans.split(",") if plan != "auto")]
    if len(plans) < 2 or any(plan not in PLANS for plan in plans):
        raise SystemExit(f"provide experimental plans from {', '.join(PLANS[1:])}")
    out.mkdir(parents=True, exist_ok=False)
    executable = cargo_binary(
        toolchain, "matrix", "bench", "-p", "matcher_rs", "--bench", "matrix", "--features", "_bench", "--no-run"
    )
    metadata = {
        "candidate": command("git", "rev-parse", "HEAD").strip(),
        "candidate_status": command("git", "status", "--porcelain", "--untracked-files=normal"),
        "toolchain": toolchain,
        "rustc": command("rustc", f"+{toolchain}", "--version").strip(),
        "backend": "LLVM (Cargo default)",
        "hardware": platform.processor(),
        "platform": platform.platform(),
        "filters": args.filters,
        "plans": plans,
        "rounds": args.rounds,
    }
    (out / "metadata.json").write_text(json.dumps(metadata, indent=2), encoding="utf-8")
    for pair in range(1, args.rounds + 1):
        order = plans if pair % 2 else plans[::-1]
        for plan in order:
            print(f"{pair}/{args.rounds} {plan}", flush=True)
            raw = run_plan(executable, args.filters, plan)
            (out / f"{pair:02d}-{plan}.tsv").write_text(raw, encoding="utf-8")
    summarize_plans(out)


def summarize_plans(out: Path) -> None:
    metadata = json.loads((out / "metadata.json").read_text(encoding="utf-8"))
    rounds = metadata["rounds"]
    observed: dict[str, dict[str, list[float]]] = {}
    reference_proofs: dict[str, str] | None = None
    for plan in metadata["plans"]:
        scenarios: dict[str, list[float]] = {}
        for pair in range(1, rounds + 1):
            raw = (out / f"{pair:02d}-{plan}.tsv").read_text(encoding="utf-8")
            proofs = parse_markers(raw, "proof")
            if reference_proofs is None:
                reference_proofs = proofs
            elif proofs != reference_proofs:
                differences = sorted(key for key in reference_proofs.keys() | proofs.keys()
                                     if reference_proofs.get(key) != proofs.get(key))
                raise RuntimeError(f"{plan} changes results for {', '.join(differences)}")
            rows = parse_result(raw)
            if not rows:
                raise RuntimeError("the filters selected no fixtures")
            for case, sample in rows.items():
                scenarios.setdefault(case, []).append(sample)
        observed[plan] = scenarios
    fixed = observed.pop("auto")
    summary = {}
    for plan, scenarios in observed.items():
        if scenarios.keys() != fixed.keys():
            raise RuntimeError(f"inconsistent scenarios for {plan}")
        summary[plan] = {}
        for case, measurements in sorted(scenarios.items()):
            baseline = fixed[case]
            if len(baseline) != rounds or len(measurements) != rounds:
                raise RuntimeError(f"missing measurement for {plan}/{case}")
            ratios = [candidate / reference for reference, candidate in zip(baseline, measurements)]
            summary[plan][case] = {
                "reference_median": statistics.median(baseline),
                "candidate_median": statistics.median(measurements),
                "paired_ratio_median": statistics.median(ratios),
                "paired_ratio_interval95": relative_interval(ratios) if len(ratios) >= 5 else None,
            }
    (out / "summary.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path, help="clean v1 checkout")
    parser.add_argument("--candidate-plan", choices=PLANS, help="force a candidate in the v1 comparison")
    parser.add_argument("--plans", help="comma-separated experimental search plans to compare with auto")
    parser.add_argument("--output", type=Path, help="new directory for raw timings")
    parser.add_argument("--summarize-plans", type=Path, help="regenerate an experimental summary from saved TSVs")
    parser.add_argument("--rounds", type=int, choices=range(1, 11), default=3)
    parser.add_argument("filters", nargs="*", help="optional case-name substrings")
    args = parser.parse_args()
    if args.candidate_plan and (args.baseline is None or args.plans or args.summarize_plans):
        parser.error("--candidate-plan requires a v1 baseline run")
    if args.summarize_plans:
        summarize_plans(args.summarize_plans)
    elif args.output is None or (args.baseline is None) == (args.plans is None):
        parser.error("provide --output and either --baseline or --plans")
    elif args.plans:
        collect_plans(args)
    else:
        collect(args)
