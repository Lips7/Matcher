from pathlib import Path
from random import Random

rng = Random(240591)
from paths import scratch as s

for group, folder in {
    "ud1": "flow/data",
    "ud2": "flow/confirm-log/work/data",
    "hold": "horizon/hold/data",
    "ordinary": "horizon/scope-log/ordinary",
    "variety": "horizon/early/variety",
}.items():
    cases = [
        line.split("\t")[0]
        for line in (s / folder / "external/index.tsv").read_text().splitlines()
        if "\tmixed\t" in line
    ]
    for label, predicate in [
        (
            "long",
            lambda case: (
                "-long-" in case
                or group == "variety"
                and int(case.split("-")[1]) >= 4096
            ),
        ),
        ("rest", lambda case: "-long-" not in case and group != "variety"),
        ("witness", lambda case: group != "variety"),
        ("batch", lambda case: "-long-" in case and group != "variety"),
    ]:
        output = []
        for case in cases:
            if predicate(case):
                apis = (
                    ["is_match"]
                    if label == "witness"
                    else ["batch_find", "batch_find_all", "batch_match_ids"]
                    if label == "batch"
                    else ["find", "find_all_into", "match_ids_into"]
                )
                for api in apis:
                    output.append(f"external/{case}/{api}")
        if not output:
            continue
        rng.shuffle(output)
        print(group, label, len(output))
        Path(f"{group}-{label}.txt").write_text("\n".join(output) + "\n")
