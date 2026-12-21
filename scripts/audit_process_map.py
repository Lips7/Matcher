"""Audit checked-in scalar maps offline. Compare with another process_map directory."""

import argparse
import json
from collections import Counter
from itertools import combinations
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read_maps(directory: Path) -> dict[str, dict[str, str]]:
    maps = {}
    for path in sorted(directory.glob("*.txt")):
        table = {}
        for line in path.read_text(encoding="utf8").split("\n"):
            if not line:
                continue
            if path.stem == "TEXT-DELETE":
                key, value = chr(int(line.removeprefix("U+"), 16)), ""
            else:
                key, value = line.split("\t", 1)
            if len(key) != 1 or key in table:
                raise ValueError(f"{path}: invalid or duplicate key {key!r}")
            table[key] = value
        maps[path.stem] = table
    if not maps:
        raise ValueError(f"No maps in {directory}")
    return maps


def collisions(words: set[str], mapping: dict[str, str]) -> int:
    table = str.maketrans(mapping)
    counts = Counter(word.translate(table) for word in words)
    return sum(n for n in counts.values() if n > 1)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument(
        "--corpus", action="store_true", help="measure full-word collisions"
    )
    args = parser.parse_args()
    maps = read_maps(ROOT / "matcher_rs/process_map")
    old = read_maps(args.baseline) if args.baseline else {}
    corpora = {}
    if args.corpus:
        for path in sorted((ROOT / "data/word").glob("*/*.txt")):
            corpora[path.stem] = set(path.read_text(encoding="utf8").splitlines()) - {
                ""
            }
    report = {}
    for name, mapping in maps.items():
        table = str.maketrans(mapping)
        unstable = [
            ch for ch, value in mapping.items() if value.translate(table) != value
        ]
        if unstable:
            raise ValueError(f"{name}: non-idempotent mappings for {unstable[:10]}")
        row = {
            "entries": len(mapping),
            "max_output_bytes": max(len(s.encode()) for s in mapping.values()),
        }
        if args.baseline:
            before = old.get(name, {})
            shared = before.keys() & mapping.keys()
            row.update(
                added=len(mapping.keys() - before.keys()),
                removed=len(before.keys() - mapping.keys()),
                changed=sum(mapping[k] != before[k] for k in shared),
            )
        for corpus, words in corpora.items():
            count = collisions(words, mapping)
            row[corpus] = count
            if name in old:
                row[corpus + "_delta"] = count - collisions(words, old[name])
        report[name] = row
    overlaps = {
        f"{a}/{b}": len(maps[a].keys() & maps[b].keys())
        for a, b in combinations(maps, 2)
        if not maps[a].keys().isdisjoint(maps[b])
    }
    print(json.dumps({"maps": report, "source_overlap": overlaps}, indent=2))


if __name__ == "__main__":
    main()
