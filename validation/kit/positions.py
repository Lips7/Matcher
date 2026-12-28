"""Independent literal witness distances in bytes, without timing or saving input text."""
import csv
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[1]


def collect(panel, path, reference):
    with reference.open() as handle:
        known = {row["case"]: row for row in csv.DictReader(handle, delimiter="\t")}
    src = path / "data" / "external"
    for line in (src / "index.tsv").read_text().splitlines():
        key, family, n, count = line.split("\t")
        if family != "literal":
            continue
        words = (src / (key + ".rules")).read_bytes().splitlines()
        docs = (src / (key + ".docs")).read_bytes().splitlines()
        if len(words) != int(count) or len(docs) != int(n) or b"" in words:
            raise ValueError(key)
        ends = []
        for doc in docs:
            end = min((i+len(w) for w in words if (i := doc.find(w)) >= 0), default=None)
            if end is not None:
                ends.append(end)
        if len(ends) != int(known[key]["matching_docs"]):
            raise ValueError(key)
        print(panel, key, n, len(ends), *(sum(x<=k for x in ends) for k in (16,64,256)),
              sum(x>256 for x in ends), len(docs)-len(ends),
              sum(ends), sum(map(len,docs)), sep="\t")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: positions.py FRESH_ROOT CONFIRM_ROOT")
    print("panel\tcase\tdocs\thits\tby16\tby64\tby256\tlater\tmiss\tsum_first_end\tbytes")
    collect("fresh", Path(sys.argv[1]), root/"logs/expected.tsv")
    collect("confirm", Path(sys.argv[2]), root/"confirm-log/expected.tsv")
