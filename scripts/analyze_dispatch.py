# /// script
# requires-python = ">=3.10"
# ///
"""Aggregate production engine sweeps and evaluate density thresholds."""

from __future__ import annotations

import argparse
import csv
import statistics
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path

BYTEWISE_ENGINE = "ac_dfa"
CHARWISE_ENGINE = "daac_charwise"
CURRENT_THRESHOLD = 0.55


@dataclass(frozen=True)
class PointKey:
    mode: str
    n: int
    pat_cjk: int
    text_cjk: int
    char_density: float
    scenario: str
    sog_eligibility: str
    text_bytes: int


@dataclass(frozen=True)
class AggregatePoint:
    key: PointKey
    engine: str
    median_us: float
    matches: int
    dfa_prefilter: bool


@dataclass(frozen=True)
class ThresholdScore:
    threshold: float
    mean_regret: float
    p95_regret: float
    max_regret: float


def load_runs(paths: list[Path]) -> list[AggregatePoint]:
    measurements: dict[tuple[PointKey, str], list[tuple[float, int, bool]]] = defaultdict(
        list
    )
    for path in paths:
        with path.open(newline="") as file:
            for row in csv.DictReader(file):
                engine = row["engine"]
                if engine not in {BYTEWISE_ENGINE, CHARWISE_ENGINE}:
                    continue
                key = PointKey(
                    mode=row["mode"],
                    n=int(row["n"]),
                    pat_cjk=int(row["pat_cjk"]),
                    text_cjk=int(row["text_cjk"]),
                    char_density=float(row["char_density"]),
                    scenario=row["scenario"],
                    sog_eligibility=row["sog_eligibility"],
                    text_bytes=int(row["text_bytes"]),
                )
                measurements[(key, engine)].append(
                    (
                        float(row["median_us"]),
                        int(row["matches"]),
                        row.get("dfa_prefilter", "false") == "true",
                    )
                )

    expected_runs = len(paths)
    aggregates = []
    for (key, engine), values in measurements.items():
        if len(values) != expected_runs:
            raise ValueError(
                f"{key} / {engine} has {len(values)} runs, expected {expected_runs}"
            )
        matches = {value[1] for value in values}
        if len(matches) != 1:
            raise ValueError(f"unstable match count for {key} / {engine}: {matches}")
        prefilters = {value[2] for value in values}
        if len(prefilters) != 1:
            raise ValueError(f"unstable DFA prefilter state for {key} / {engine}")
        aggregates.append(
            AggregatePoint(
                key=key,
                engine=engine,
                median_us=statistics.median(value[0] for value in values),
                matches=matches.pop(),
                dfa_prefilter=prefilters.pop(),
            )
        )
    return aggregates


def pair_engines(
    points: list[AggregatePoint],
) -> dict[PointKey, dict[str, AggregatePoint]]:
    pairs: dict[PointKey, dict[str, AggregatePoint]] = defaultdict(dict)
    for point in points:
        pairs[point.key][point.engine] = point

    for key, engines in pairs.items():
        missing = {BYTEWISE_ENGINE, CHARWISE_ENGINE} - engines.keys()
        if missing:
            raise ValueError(f"missing engines for {key}: {sorted(missing)}")
        match_counts = {point.matches for point in engines.values()}
        if len(match_counts) != 1:
            raise ValueError(
                f"engine match-count disagreement for {key}: {match_counts}"
            )
    return pairs


def percentile(values: list[float], fraction: float) -> float:
    values = sorted(values)
    index = round((len(values) - 1) * fraction)
    return values[index]


def score_threshold(
    pairs: dict[PointKey, dict[str, AggregatePoint]], threshold: float
) -> ThresholdScore:
    regrets = []
    for key, engines in pairs.items():
        selected = BYTEWISE_ENGINE if key.char_density >= threshold else CHARWISE_ENGINE
        selected_time = engines[selected].median_us
        best_time = min(point.median_us for point in engines.values())
        regrets.append(selected_time / best_time - 1.0)
    return ThresholdScore(
        threshold=threshold,
        mean_regret=statistics.fmean(regrets),
        p95_regret=percentile(regrets, 0.95),
        max_regret=max(regrets),
    )


def best_threshold(pairs: dict[PointKey, dict[str, AggregatePoint]]) -> ThresholdScore:
    candidates = [index / 1000 for index in range(330, 1002)]
    return min(
        (score_threshold(pairs, threshold) for threshold in candidates),
        key=lambda score: (score.mean_regret, score.p95_regret, score.max_regret),
    )


def format_pct(value: float) -> str:
    return f"{value * 100:6.1f}%"


def report_slice(label: str, pairs: dict[PointKey, dict[str, AggregatePoint]]) -> None:
    best = best_threshold(pairs)
    current = score_threshold(pairs, CURRENT_THRESHOLD)
    print(
        f"{label:38} {len(pairs):5d}  {best.threshold:5.3f} "
        f"{format_pct(best.mean_regret)} {format_pct(best.p95_regret)} "
        f"{format_pct(best.max_regret)}  {format_pct(current.mean_regret)} "
        f"{format_pct(current.p95_regret)} {format_pct(current.max_regret)}"
    )


def report_observable_buckets(
    pairs: dict[PointKey, dict[str, AggregatePoint]],
) -> None:
    """Report minimax dispatch quality using only signals known before scanning."""
    buckets: dict[tuple[str, int, float, bool], list[dict[str, AggregatePoint]]] = defaultdict(
        list
    )
    for key, engines in pairs.items():
        buckets[
            (
                key.mode,
                key.text_bytes,
                key.char_density,
                engines[BYTEWISE_ENGINE].dfa_prefilter,
            )
        ].append(engines)

    stable = 0
    print("\nobservable buckets (mode, bytes, density, Teddy) with <=3% minimax regret:")
    for (mode, text_bytes, density, has_prefilter), points in sorted(buckets.items()):
        regrets = {}
        for engine in (BYTEWISE_ENGINE, CHARWISE_ENGINE):
            regrets[engine] = max(
                point[engine].median_us
                / min(candidate.median_us for candidate in point.values())
                - 1.0
                for point in points
            )
        winner = min(regrets, key=regrets.__getitem__)
        if regrets[winner] <= 0.03:
            stable += 1
            print(
                f"{mode:12} {text_bytes:7} {density:5.3f} "
                f"{has_prefilter!s:5} -> {winner:14} "
                f"worst {format_pct(regrets[winner])} ({len(points)} hidden cases)"
            )
    print(f"stable buckets: {stable}/{len(buckets)}")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("csv", nargs="+", type=Path)
    args = parser.parse_args()

    pairs = pair_engines(load_runs(args.csv))
    print(
        f"Validated {len(pairs)} paired points across {len(args.csv)} independent runs."
    )
    print(
        "slice                                  points  best   best mean best p95 "
        "best max   0.55 mean 0.55 p95 0.55 max"
    )

    for mode in sorted({key.mode for key in pairs}):
        mode_pairs = {key: value for key, value in pairs.items() if key.mode == mode}
        report_slice(mode, mode_pairs)

    print()
    for mode in sorted({key.mode for key in pairs}):
        scenarios = sorted({key.scenario for key in pairs if key.mode == mode})
        sog_classes = sorted({key.sog_eligibility for key in pairs if key.mode == mode})
        for scenario in scenarios:
            for sog in sog_classes:
                selected = {
                    key: value
                    for key, value in pairs.items()
                    if key.mode == mode
                    and key.scenario == scenario
                    and key.sog_eligibility == sog
                }
                report_slice(f"{mode}/{scenario}/{sog}", selected)

    report_observable_buckets(pairs)


if __name__ == "__main__":
    main()
