"""Replay the 1024-skip natural low-frequency vocabulary panel.

Vocabulary ordering and filtering intentionally match twentyfifth/reserve/generate.py.
The frozen source sentences are copied from twentyfifth/hold/data/external.
"""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import csv
import re

ROOT = Path(__file__).resolve().parent
RESERVE = ROOT.parents[1] / "twentyfifth" / "reserve"
HOLD_DATA = ROOT.parents[1] / "twentyfifth" / "hold" / "data" / "external"
INPUT = RESERVE / "inputs"
DATA = ROOT / "data" / "external"
MAP = Path("/workspace/Matcher/matcher_rs/process_map/NORMALIZE.txt")
TREES = {"et": "et_edt", "fi": "fi_tdt", "pl": "pl_pdb", "sr": "sr_set", "tr": "tr_imst"}
BANDS = ("short", "medium", "long")


def digest(blob):
    return sha256(blob).hexdigest()


def parse_tokens(path):
    tokens = []
    data = path.read_text(encoding="utf8")
    for line in data.splitlines():
        cols = line.split("\t")
        if len(cols) >= 2 and re.fullmatch(r"\d+", cols[0]):
            tokens.append(cols[1])
    return tokens


def selected_vocab(tokens, n, skip=1024):
    freq = Counter(t for t in tokens if t and any(c.isalpha() for c in t)
                   and not any(c.isspace() or c in "&|~{}\\\r\n\t" for c in t))
    ranked = sorted(freq, key=lambda t: (-freq[t], -len(t), digest(("reserve-r216\0" + t).encode())))
    out = []
    seen = set()
    for i, token in enumerate(ranked):
        if i < skip:
            continue
        value = token
        if value in seen or not value or any(c.isspace() or c in "&|~{}\\\r\n\t" for c in value):
            continue
        out.append(value)
        seen.add(value)
        if len(out) == n:
            break
    if len(out) != n:
        raise ValueError(f"needed {n} unique terms after skip={skip}; got {len(out)}")
    return out


def main():
    DATA.mkdir(parents=True, exist_ok=True)
    source_rows = {}
    with (HOLD_DATA / "index.tsv").open(encoding="utf8", newline="") as handle:
        for label, mode, rows, count in csv.reader(handle, delimiter="\t"):
            if mode == "mixed" and label.endswith("-r48-mixed"):
                source_rows[label[:-len("-r48-mixed")]] = rows
    index = []
    for lang, stem in TREES.items():
        tokens = parse_tokens(INPUT / f"{stem}-ud-train.conllu")
        vocabularies = {n: selected_vocab(tokens, n, 1024) for n in (48, 256)}
        for band in BANDS:
            # Holdout docs are the exact source text used by the corresponding
            # original panel; the two scales and modes share those same bytes.
            source = HOLD_DATA / f"{lang}-{band}-r48-mixed.docs"
            docs = source.read_bytes()
            for n in (48, 256):
                rules = ("\n".join(vocabularies[n]) + "\n").encode("utf8")
                for mode in ("mixed", "normalize"):
                    label = f"{lang}-{band}-t{n}-{mode}"
                    (DATA / f"{label}.docs").write_bytes(docs)
                    (DATA / f"{label}.rules").write_bytes(rules)
                    index.append((label, mode, source_rows[f"{lang}-{band}"], str(n)))
    with (DATA / "index.tsv").open("w", encoding="utf8", newline="") as handle:
        csv.writer(handle, delimiter="\t", lineterminator="\n").writerows(index)
    (ROOT / "generated.sha256").write_text(
        "".join(f"{digest(path.read_bytes())}  {path.name}\n" for path in sorted(DATA.iterdir())),
        encoding="ascii",
    )
    print(f"{len(index)} cases; 5 sources; 3 lengths; 2 scales; 2 modes")


if __name__ == "__main__":
    main()
