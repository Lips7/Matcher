#!/usr/bin/env python3
"""Build deterministic held-out Unicode literal panels from local UD 2.16 files."""
from __future__ import annotations

import argparse
from collections import Counter
from hashlib import sha256
from pathlib import Path
import random
import shutil
import unicodedata

# These language train files are used by continuum/main/unseen and are excluded
# together with their paired test files so every included language is held out.
EXCLUDED_TRAIN = frozenset({
    "bg_btb-ud-train.conllu",
    "fa_seraji-ud-train.conllu",
    "hy_armtdp-ud-train.conllu",
    "ka_glc-ud-train.conllu",
    "mr_ufal-ud-train.conllu",
    "ta_ttb-ud-train.conllu",
    "uk_iu-ud-train.conllu",
    "ur_udtb-ud-train.conllu",
})
RANKS = (0, 768)
SIZES = (256, 1024)
SHORT_BYTES = (12, 120)
MEDIUM_BYTES = (320, 1000)
SHORT_LIMIT = 80
MEDIUM_LIMIT = 40
SINGLE_APIS = ("is_match", "find", "match_ids_into", "find_all_into")
BATCH_APIS = ("batch_is_match", "batch_find", "batch_match_ids", "batch_find_all")
SHUFFLE_SEEDS = {"short": 729_301, "medium": 729_302, "batch": 729_303}


def text_and_words(path: Path) -> tuple[list[str], Counter[str]]:
    sentences: list[str] = []
    words: Counter[str] = Counter()
    with path.open(encoding="utf-8") as source:
        for line in source:
            if line.startswith("# text = "):
                text = " ".join(line[9:].split())
                if text:
                    sentences.append(text)
            elif line and line[0].isdigit():
                columns = line.rstrip("\n").split("\t")
                if len(columns) < 2:
                    continue
                word = columns[1]
                if len(word) >= 2 and all(unicodedata.category(ch)[0] in "LM" for ch in word):
                    words[word] += 1
    return sentences, words


def digest(text: str) -> bytes:
    return sha256(text.encode("utf-8")).digest()


def unique_test_documents(train: list[str], test: list[str]) -> list[str]:
    train_keys = {text.casefold() for text in train}
    seen = set(train_keys)
    docs: list[str] = []
    for text in test:
        key = text.casefold()
        if key not in seen:
            seen.add(key)
            docs.append(text)
    if any(doc.casefold() in train_keys for doc in docs):
        raise AssertionError("train/test document overlap")
    return docs


def medium_documents(sentences: list[str], excluded: set[str]) -> list[str]:
    # Pack disjoint test sentences without crossing the requested byte ceiling.
    ordered = sorted((s for s in sentences if s not in excluded), key=digest)
    result: list[str] = []
    buffer: list[str] = []
    for sentence in ordered:
        if len(sentence.encode("utf-8")) > MEDIUM_BYTES[1]:
            continue
        candidate = " ".join((*buffer, sentence))
        if buffer and len(candidate.encode("utf-8")) > MEDIUM_BYTES[1]:
            packed = " ".join(buffer)
            if MEDIUM_BYTES[0] <= len(packed.encode("utf-8")) <= MEDIUM_BYTES[1]:
                result.append(packed)
            buffer = []
            candidate = sentence
        buffer.append(sentence)
        if len(candidate.encode("utf-8")) >= MEDIUM_BYTES[0]:
            result.append(candidate)
            buffer = []
    if buffer:
        packed = " ".join(buffer)
        if MEDIUM_BYTES[0] <= len(packed.encode("utf-8")) <= MEDIUM_BYTES[1]:
            result.append(packed)
    return sorted(set(result), key=digest)[:MEDIUM_LIMIT]


def write_rows(path: Path, rows: list[str]) -> None:
    path.write_text("\n".join(rows) + "\n", encoding="utf-8")


def make_manifest(out: Path) -> None:
    paths = sorted(
        path for subdir in (out / "data", out / "plans")
        for path in subdir.rglob("*") if path.is_file()
    )
    paths.extend([out / "stats.tsv"])
    rows = [
        f"{sha256(path.read_bytes()).hexdigest()}  {path.relative_to(out).as_posix()}"
        for path in sorted(set(paths))
    ]
    write_rows(out / "manifest.sha256", rows)


def generate(inputs: Path, out: Path) -> None:
    inputs = inputs.resolve()
    out = out.resolve()
    if inputs == out or out in inputs.parents:
        raise ValueError("--out must be separate from and outside --inputs")
    train_files = sorted(inputs.glob("*-ud-train.conllu"))
    if not train_files:
        raise ValueError(f"no *-ud-train.conllu files under {inputs}")

    (out / "data/external").mkdir(parents=True, exist_ok=True)
    (out / "plans").mkdir(parents=True, exist_ok=True)
    shutil.rmtree(out / "data/external")
    (out / "data/external").mkdir(parents=True)
    shutil.rmtree(out / "plans")
    (out / "plans").mkdir(parents=True)

    records: list[str] = []
    stats = ["case\tlanguage\tband\trank\tsize\tdocs\tdoc_bytes\thit_docs\trule_doc_hits"]
    plans = {"short": [], "medium": [], "batch": []}
    languages = 0

    for train_path in train_files:
        if train_path.name in EXCLUDED_TRAIN:
            continue
        test_path = inputs / train_path.name.replace("-train.conllu", "-test.conllu")
        if not test_path.is_file():
            raise FileNotFoundError(test_path)
        train_docs, counts = text_and_words(train_path)
        test_raw, _ = text_and_words(test_path)
        docs = unique_test_documents(train_docs, test_raw)
        short = sorted(
            (doc for doc in docs if SHORT_BYTES[0] <= len(doc.encode("utf-8")) <= SHORT_BYTES[1]),
            key=digest,
        )[:SHORT_LIMIT]
        short_set = set(short)
        medium = medium_documents(docs, short_set)
        if not short or not medium:
            raise ValueError(f"{train_path.name}: no usable short or medium documents")

        words = sorted(counts, key=lambda word: (-counts[word], digest(word)))
        if len(words) < max(RANKS) + max(SIZES):
            raise ValueError(f"{train_path.name}: only {len(words)} eligible word forms")
        language = train_path.name.removesuffix("-ud-train.conllu").replace("_", "")
        languages += 1
        for rank in RANKS:
            for size in SIZES:
                rules = words[rank:rank + size]
                if len(rules) != size:
                    raise AssertionError(f"incomplete rank/size panel: {language} {rank} {size}")
                for band, band_docs in (("short", short), ("medium", medium)):
                    case = f"{language}-{band}-rank{rank}n{size}"
                    data = out / "data/external"
                    write_rows(data / f"{case}.rules", rules)
                    write_rows(data / f"{case}.docs", band_docs)
                    doc_bytes = sum(len(doc.encode("utf-8")) for doc in band_docs)
                    hit_docs = sum(any(rule in doc for rule in rules) for doc in band_docs)
                    rule_doc_hits = sum(rule in doc for rule in rules for doc in band_docs)
                    records.append(f"{case}\tliteral\t{len(band_docs)}\t{size}")
                    stats.append(
                        f"{case}\t{language}\t{band}\t{rank}\t{size}\t{len(band_docs)}\t"
                        f"{doc_bytes}\t{hit_docs}\t{rule_doc_hits}"
                    )
                    for api in SINGLE_APIS:
                        plans[band].append(f"external/{case}/{api}")
                    for api in BATCH_APIS:
                        plans["batch"].append(f"external/{case}/{api}")

    if languages == 0:
        raise ValueError("all input train files were excluded")
    write_rows(out / "data/external/index.tsv", records)
    write_rows(out / "stats.tsv", stats)
    for name, rows in plans.items():
        random.Random(SHUFFLE_SEEDS[name]).shuffle(rows)
        write_rows(out / "plans" / f"shift-{name}.txt", rows)
    make_manifest(out)
    print(f"languages={languages} cases={len(records)} short_cells={len(plans['short'])} "
          f"medium_cells={len(plans['medium'])} batch_cells={len(plans['batch'])}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inputs", type=Path, required=True, help="directory of UD 2.16 conllu files")
    parser.add_argument("--out", type=Path, required=True, help="new dataset output directory")
    args = parser.parse_args()
    generate(args.inputs, args.out)


if __name__ == "__main__":
    main()
