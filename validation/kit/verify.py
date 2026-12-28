"""Run each external selector and serial peer in paired mode with zero timed passes."""

import argparse
import os
import subprocess
from pathlib import Path

APIS = ("batch_is_match", "batch_find_any", "batch_match_ids", "batch_find", "batch_find_all")


def proof(exe, case, query):
    child = subprocess.run(
        [exe, case, query, "--paired"],
        input="0\n",
        env={**os.environ, "MATCHER_EXTERNAL_REPORT": "1"},
        text=True,
        capture_output=True,
    )
    observed = child.stdout.splitlines()
    if child.returncode or len(observed) != 2 or observed[0] != "ready":
        raise ValueError(f"Failed {case}/{query}: {child.stdout} {child.stderr}")
    units, fingerprint = observed[1].split()
    record = child.stderr.strip().split("\t")
    if len(record) != 8 or "/".join(record[:2]) != case or record[2] != units:
        raise ValueError(f"Unexpected report for {case}/{query}: {child.stderr}")
    return "\t".join(record + [fingerprint])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", type=Path)
    args = parser.parse_args()
    if not os.getenv("MATCHER_BENCH_DATA"):
        parser.error("set MATCHER_BENCH_DATA")
    index = Path(os.environ["MATCHER_BENCH_DATA"]) / "external" / "index.tsv"
    cases = [f"external/{line.split()[0]}/{api}" for line in index.read_text().splitlines() for api in APIS]
    groups = {}
    for cell in cases:
        case, api = cell.rsplit("/", 1)
        groups.setdefault(case, []).append(api)
    if len(groups) != 72 or any(tuple(cells) != APIS for cells in groups.values()):
        parser.error("missing or duplicated cases or contracts")
    print("suite\tcase\tdocs\tbytes\tmatching_docs\thits\tproof\tdictionary\tcomparison")
    for case, batch in groups.items():
        records = {
            proof(args.profile.resolve(), case, query)
            for api in batch
            for query in (api, api.removeprefix("batch_"))
        }
        if len(records) != 1:
            raise ValueError(f"Proof changed across selectors of {case}: {records}")
        print(records.pop(), flush=True)


if __name__ == "__main__":
    main()
