"""Record a verified workload and summarize sampled stacks, or collect hardware counters."""

import argparse
import gzip
import json
import os
import platform
import shutil
import subprocess
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path


def stacks(thread, libs, symbols):
    frames = thread["frameTable"]
    funcs = thread["funcTable"]
    resources = thread["resourceTable"]
    strings = thread["stringArray"]
    table = thread["stackTable"]
    result = []
    for prefix, frame in zip(table["prefix"], table["frame"]):
        func = frames["func"][frame]
        resource = funcs["resource"][func]
        lib = (
            resources["lib"][resource]
            if resource is not None and resource >= 0
            else None
        )
        name = strings[funcs["name"][func]]
        if lib is not None and lib >= 0:
            key = (libs[lib]["debugName"], frames["address"][frame])
            name = symbols.get(key, name)
        result.append((() if prefix is None else result[prefix]) + (name,))
    return result


def summarize(profile, syms, query):
    strings = syms["string_table"]
    symbols = {
        (lib["debug_name"], addr): strings[lib["symbol_table"][index]["symbol"]]
        for lib in syms["data"]
        for addr, index in lib["known_addresses"]
        if index is not None
    }
    samples = []
    use_cpu = all(
        t["samples"].get("threadCPUDelta") is not None for t in profile["threads"]
    )
    unit = (
        profile.get("meta", {})
        .get("sampleUnits", {})
        .get("threadCPUDelta", "CPU units")
        if use_cpu
        else "weighted samples"
    )
    for thread in profile["threads"]:
        paths = stacks(thread, profile["libs"], symbols)
        data = thread["samples"]
        for pos, index in enumerate(data["stack"]):
            if index is None:
                continue
            path = paths[index]
            if use_cpu:
                weight = data["threadCPUDelta"][pos] or 0
            else:
                weight = data["weight"][pos] if data.get("weight") else 1
            if query == "build":
                measured = any(
                    "Dictionary" in f and f.endswith("::build") for f in path
                )
            else:
                measured = any("::Cpu " in f and f.endswith("::query") for f in path)
            samples.append((measured, path, weight))

    if not any(measured for measured, _, _ in samples):
        raise ValueError(
            "No symbolicated workload samples. Inspect the raw profile or increase duration."
        )
    leaves, inclusive = Counter(), Counter()
    for measured, path, weight in samples:
        if not measured:
            continue
        leaves[path[-1]] += weight
        inclusive.update({name: weight for name in set(path)})
    if not sum(leaves.values()):
        raise ValueError("No CPU activity recorded for this workload")
    return leaves, inclusive, unit


def report(path, case, query):
    with gzip.open(path, "rt") as f:
        data = json.load(f)
    syms = json.loads(path.with_suffix(".syms.json").read_text())
    leaves, inclusive, unit = summarize(data, syms, query)
    count = sum(leaves.values())
    lines = [f"{case} {query} · {count} {unit}", "self_pct\tinclusive_pct\tsymbol"]
    for name in sorted(
        inclusive, key=lambda name: (-leaves[name], -inclusive[name], name)
    ):
        hits = leaves[name]
        lines.append(f"{hits / count:.2%}\t{inclusive[name] / count:.2%}\t{name}")
    out = path.with_suffix(".hotspots.txt")
    out.write_text("\n".join(lines) + "\n")
    print("\n".join(lines[:12]))
    print(f"Hotspots saved to {out}")


def build_profiler(runner, target_dir):
    # Use the executable from this build, even when several hashed binaries exist.
    env = dict(
        os.environ, CARGO_TARGET_DIR=str(target_dir), CARGO_PROFILE_BENCH_DEBUG="2"
    )
    command = [
        runner,
        "build",
        "--locked",
        "--profile",
        "bench",
        "-p",
        "matcher_rs",
        "--bench",
        "profile",
        "--message-format=json-render-diagnostics",
    ]
    result = subprocess.run(
        command, env=env, stdout=subprocess.PIPE, text=True, check=True
    )
    for line in result.stdout.splitlines():
        event = json.loads(line)
        if (
            event["reason"] == "compiler-artifact"
            and event["target"]["name"] == "profile"
            and "bench" in event["target"]["kind"]
            and event["executable"]
        ):
            return event["executable"]
    raise ValueError("Build produced no profiling executable")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runner", required=True)
    parser.add_argument("--target-dir", type=Path, required=True)
    parser.add_argument("case")
    parser.add_argument("query")
    parser.add_argument("seconds", type=int)
    parser.add_argument("--hardware", action="store_true")
    args = parser.parse_args()
    if args.seconds <= 0:
        parser.error("duration must be positive")
    binary = build_profiler(args.runner, args.target_dir)
    command = [binary, args.case, args.query, str(args.seconds)]
    stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    base = args.target_dir / f"profile-{stamp}-{os.getpid()}"
    if args.hardware:
        if platform.system() == "Darwin" and shutil.which("xctrace"):
            out = base.with_suffix(".trace")
            subprocess.run(
                [
                    "xctrace",
                    "record",
                    "--template",
                    "CPU Counters",
                    "--output",
                    out,
                    "--launch",
                    "--",
                    *command,
                ],
                check=True,
            )
        elif platform.system() == "Linux" and shutil.which("perf"):
            out = base.with_suffix(".stat")
            subprocess.run(
                [
                    "perf",
                    "stat",
                    "-e",
                    "cycles,instructions,branches,branch-misses,cache-misses",
                    "-o",
                    out,
                    "--",
                    *command,
                ],
                check=True,
            )
        else:
            parser.error(
                "hardware profiling requires xctrace on macOS or perf on Linux"
            )
        print(f"Process-wide hardware profile saved to {out}")
        return
    path = base.with_suffix(".json.gz")
    subprocess.run(
        [
            "samply",
            "record",
            "--save-only",
            "--unstable-presymbolicate",
            "-r",
            "1000",
            "-o",
            path,
            "--",
            *command,
        ],
        check=True,
    )
    print(f"Profile saved to {path}")
    report(path, args.case, args.query)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        raise SystemExit(f"Profile unavailable: {error}") from None
