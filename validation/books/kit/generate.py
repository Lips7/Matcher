#!/usr/bin/env python3
"""Recreate three disjoint, public-text case-change panels and their proof table."""
from __future__ import annotations

import argparse
import bisect
import csv
import hashlib
import re
import struct
from collections import Counter
from pathlib import Path

KIT = Path(__file__).resolve().parent
BOOKS = KIT.parent
DEFAULT_SOURCES = BOOKS / "texts"
DEFAULT_OUT = BOOKS / "prepared"
DEFAULT_REPO = Path("/workspace/Matcher")
SPECS = (
    ("books-fr", "800", "Le tour du monde en quatre-vingts jours", "Jules Verne", "French", 1873),
    ("books-de", "22367", "Die Verwandlung", "Franz Kafka", "German", 1915),
    ("books-es", "2000", "Don Quijote", "Miguel de Cervantes Saavedra", "Spanish", 1605),
)
SIZES = (("short", 70, 0.30), ("medium", 400, 0.25), ("long", 4096, 0.12))
RULE_COUNTS = (24, 128, 512)
APIS = ("is_match", "find", "match_ids_into", "find_all_into",
        "batch_is_match", "batch_find", "batch_match_ids", "batch_find_all")
SEED = 0xcbf29ce484222325


def sha(data: bytes | str) -> str:
    if isinstance(data, str):
        data = data.encode("utf-8")
    return hashlib.sha256(data).hexdigest()


def table(path: Path, rows) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="") as f:
        csv.writer(f, delimiter="\t", lineterminator="\n").writerows(rows)


def lines(path: Path, values) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(("\n".join(values) + "\n").encode("utf-8"))


def fold(h: int, blob: bytes) -> int:
    for octet in blob:
        h = ((h ^ octet) * 0x100000001b3) & 0xffffffffffffffff
    return h


def u64(n: int) -> bytes:
    return struct.pack("<Q", n)


def view(doc: str, mapping: dict[str, str]):
    out, spans = [], []
    start = 0
    for ch in doc:
        end = start + len(ch.encode("utf-8"))
        transformed = mapping.get(ch, ch)
        if not transformed:
            raise ValueError("normalization map deletes a source scalar")
        out.append(transformed)
        spans.extend([(start, end)] * len(transformed))
        start = end
    return "".join(out), spans


def first(viewed, word: str, guarded: bool = False):
    text, spans = viewed

    def word_char(pos: int) -> bool:
        return 0 <= pos < len(text) and (text[pos] == "_" or text[pos].isalnum())

    pos = text.find(word)
    while pos >= 0:
        end = pos + len(word)
        if not guarded or not (word_char(pos - 1) or word_char(end)):
            return spans[pos][0], spans[end - 1][1]
        pos = text.find(word, pos + 1)
    return None


def proof_case(rules: list[str], docs: list[str], mapping: dict[str, str]):
    parsed = []
    for i, rule in enumerate(rules):
        a, op, b = re.split("([&~])", rule)
        guarded = a.startswith(r"\b")
        if guarded:
            if not a.endswith(r"\b"):
                raise ValueError("bad guarded expression")
            a = a[2:-2]
        normalized = i % 2 == 1
        if not a.isalpha() or not b.isalpha() or a == b or op not in ("&", "~"):
            raise ValueError(f"bad generated expression at rule {i}")
        encoded = rule.encode("utf-8")
        meta = struct.pack("<HBQ", 4 if normalized else 0, 1, len(encoded)) + encoded
        parsed.append((a, guarded, op, b, normalized, meta))

    rule_digest = fold(SEED, u64(len(rules)))
    for i, item in enumerate(parsed):
        rule_digest = fold(rule_digest, struct.pack("<I", i) + item[-1])
    result = SEED
    byte_count = hits = matching_docs = 0
    for doc in docs:
        encoded_doc = doc.encode("utf-8")
        byte_count += len(encoded_doc)
        result = fold(result, u64(len(encoded_doc)) + encoded_doc)
        raw_view, norm_view = view(doc, {}), view(doc, mapping)
        found = []
        for rid, (a, guarded, op, b, normalized, meta) in enumerate(parsed):
            text_view = norm_view if normalized else raw_view
            left = first(text_view, a, guarded)
            if left is None:
                continue
            right = first(text_view, b)
            if op == "&":
                if right is None:
                    continue
                interval = min(left[0], right[0]), max(left[1], right[1])
            elif right is None:
                interval = left
            else:
                continue
            found.append(struct.pack("<IQQ", rid, *interval) + meta)
        matching_docs += bool(found)
        hits += len(found)
        result = fold(result, u64(len(found)) + b"".join(found))
    proof = fold(rule_digest, u64(result))
    return byte_count, matching_docs, hits, f"{result:016x}", f"{rule_digest:016x}", f"{proof:016x}"


def read_body(path: Path) -> tuple[list[str], str]:
    raw = path.read_bytes()
    text = raw.decode("utf-8-sig")
    lines_in = text.splitlines()
    starts = [i for i, x in enumerate(lines_in) if x.startswith("*** START OF THE PROJECT GUTENBERG EBOOK")]
    ends = [i for i, x in enumerate(lines_in) if x.startswith("*** END OF THE PROJECT GUTENBERG EBOOK")]
    if len(starts) != 1 or len(ends) != 1 or starts[0] >= ends[0]:
        raise ValueError(f"Gutenberg body markers missing or ambiguous in {path}")
    body = "\n".join(lines_in[starts[0] + 1:ends[0]])
    paragraphs = []
    seen = set()
    for raw_paragraph in re.split(r"\n\s*\n", body):
        paragraph = re.sub(r"\s+", " ", raw_paragraph).strip()
        words = re.findall(r"[^\W\d_]+", paragraph, flags=re.UNICODE)
        if len(words) < 3 or sum(ch.isalpha() for ch in paragraph) < 20:
            continue
        if paragraph not in seen:
            paragraphs.append(paragraph)
            seen.add(paragraph)
    return paragraphs, sha(raw)


def char_byte_offsets(text: str) -> list[int]:
    offsets = [0]
    for ch in text:
        offsets.append(offsets[-1] + len(ch.encode("utf-8")))
    return offsets


def make_documents(document_paragraphs: list[str]) -> tuple[dict[str, list[str]], dict[str, list[tuple[int, int]]]]:
    stream = " ".join(document_paragraphs)
    byte_offsets = char_byte_offsets(stream)
    token_ranges = [(byte_offsets[m.start()], byte_offsets[m.end()])
                    for m in re.finditer(r"\S+", stream)]
    starts = [a for a, _ in token_ranges]
    ends = [b for _, b in token_ranges]
    total = byte_offsets[-1]
    blocked: list[tuple[int, int]] = []
    docs: dict[str, list[str]] = {}
    source_ranges: dict[str, list[tuple[int, int]]] = {}
    stream_bytes = stream.encode("utf-8")

    for label, target, tolerance in sorted(SIZES, key=lambda item: -item[1]):
        low = max(1, int(target * (1 - tolerance)))
        high = int(target * (1 + tolerance))
        candidates = []
        for start in starts:
            min_end = start + low
            max_end = min(total, start + high)
            left = bisect.bisect_left(ends, min_end)
            right = bisect.bisect_right(ends, max_end)
            if left >= right:
                continue
            end_index = min(range(left, right), key=lambda k: (abs(ends[k] - (start + target)), ends[k]))
            end = ends[end_index]
            if end - start < low or end - start > high:
                continue
            candidates.append((start, end))
        selected: list[tuple[int, int]] = []
        for i in range(12):
            goal = (i + 0.5) * max(0, total - target) / 12
            ordered = sorted(candidates, key=lambda r: (abs(r[0] - goal), abs((r[1] - r[0]) - target), r[0]))
            choice = next((r for r in ordered if all(r[1] <= a or r[0] >= b for a, b in blocked)), None)
            if choice is None:
                raise ValueError(f"not enough disjoint {label} text fragments ({len(selected)}/12)")
            selected.append(choice)
            blocked.append(choice)
        selected.sort()
        values = [stream_bytes[a:b].decode("utf-8") for a, b in selected]
        if len(set(values)) != 12:
            raise ValueError(f"duplicate {label} document fragments")
        docs[label] = values
        source_ranges[label] = selected
    return docs, source_ranges


def words_from_paragraphs(paragraphs: list[str], mapping: dict[str, str]):
    raw_counts: Counter[str] = Counter()
    norm_counts: Counter[str] = Counter()
    raw_changed_ascii: Counter[str] = Counter()
    raw_changed_nonascii: Counter[str] = Counter()
    raw_stable_ascii: Counter[str] = Counter()
    raw_stable_nonascii: Counter[str] = Counter()
    norm_changed_ascii: Counter[str] = Counter()
    norm_changed_nonascii: Counter[str] = Counter()
    norm_stable_ascii: Counter[str] = Counter()
    norm_stable_nonascii: Counter[str] = Counter()
    translation = str.maketrans(mapping)
    token_re = re.compile(r"[^\W\d_]+", flags=re.UNICODE)
    for paragraph in paragraphs:
        for token in token_re.findall(paragraph):
            if token.isalpha():
                raw_counts[token] += 1
                normalized = token.translate(translation)
                if normalized.isalpha() and normalized.translate(translation) == normalized:
                    norm_counts[normalized] += 1
                    if normalized != token:
                        group = norm_changed_nonascii if not token.isascii() else norm_changed_ascii
                    else:
                        group = norm_stable_nonascii if not token.isascii() else norm_stable_ascii
                    group[normalized] += 1
                group = (raw_changed_nonascii if not token.isascii() else raw_changed_ascii) if normalized != token else (raw_stable_nonascii if not token.isascii() else raw_stable_ascii)
                group[token] += 1

    def rank(counter: Counter[str]) -> list[str]:
        return sorted(counter, key=lambda w: (-counter[w], sha("book-term-v1\0" + w), w))

    def interleave(groups: list[Counter[str]]) -> list[str]:
        ranked = [rank(group) for group in groups]
        result, seen = [], set()
        while any(ranked):
            for group in ranked:
                if group:
                    word = group.pop(0)
                    if word not in seen:
                        seen.add(word)
                        result.append(word)
        return result

    raw_rank = interleave([raw_changed_nonascii, raw_changed_ascii, raw_stable_nonascii, raw_stable_ascii])
    norm_rank = interleave([norm_changed_nonascii, norm_changed_ascii, norm_stable_nonascii, norm_stable_ascii])
    norm_from_change = set(norm_changed_ascii) | set(norm_changed_nonascii)
    return raw_rank, norm_rank, raw_counts, norm_counts, norm_from_change


def make_rules(count: int, raw_pool: list[str], norm_pool: list[str]) -> list[str]:
    each = count // 2
    if count % 2 or len(raw_pool) < each or len(norm_pool) < each:
        raise ValueError("source text lacks enough raw/normalized terms")
    rules = []
    for i in range(count):
        normalized = i % 2 == 1
        pool = norm_pool if normalized else raw_pool
        j = i // 2
        a = pool[j]
        b = pool[(j + max(1, min(5, each - 1))) % each]
        op = "&" if (j % 2 == 0) else "~"
        guarded = i % 4 in (0, 3)
        if a == b:
            raise ValueError("generated duplicate operands")
        rules.append((r"\b" + a + r"\b" if guarded else a) + op + b)
    if not all(any(("&" if op == "&" else "~") in r for r in rules) for op in ("&", "~")):
        raise ValueError("operator coverage failed")
    return rules


def load_mapping(repo: Path) -> tuple[dict[str, str], str]:
    path = repo / "matcher_rs/process_map/NORMALIZE.txt"
    blob = path.read_bytes()
    pin_rows = list(csv.DictReader((KIT / "source-pins.tsv").open(encoding="utf-8"), delimiter="\t"))
    expected = next(row["sha256"] for row in pin_rows if row["kind"] == "map")
    if sha(blob) != expected:
        raise ValueError(f"normalization map checksum mismatch: {path}")
    mapping = dict(line.split("\t", 1) for line in blob.decode("utf-8").splitlines())
    return mapping, sha(blob)


def load_pinned_sources(sources: Path) -> dict[str, Path]:
    rows = list(csv.DictReader((KIT / "source-pins.tsv").open(encoding="utf-8"), delimiter="\t"))
    result = {}
    for row in rows:
        if row["kind"] != "book":
            continue
        path = sources / row["file"]
        if not path.is_file() or sha(path.read_bytes()) != row["sha256"]:
            raise ValueError(f"source checksum mismatch or missing input: {path}")
        result[row["id"]] = path
    if set(result) != {spec[1] for spec in SPECS}:
        raise ValueError("source pins do not cover all three books")
    return result


def generate(sources: Path, out: Path, repo: Path, refresh_expected: bool = False) -> None:
    mapping, map_hash = load_mapping(repo)
    source_paths = load_pinned_sources(sources)
    external, plans = out / "data/external", out / "plans"
    external.mkdir(parents=True, exist_ok=True)
    plans.mkdir(parents=True, exist_ok=True)
    indexes = []
    expected = [("panel", "cell", "units_per_pass", "proof")]
    caseproofs = [("case", "docs", "bytes", "matching_docs", "hits", "result_digest", "rule_digest", "proof")]
    source_audit = [("panel", "ebook", "unique_paragraphs", "train_paragraphs", "doc_paragraphs",
                     "train_sha256", "doc_partition_sha256", "doc_stream_sha256", "doc_ascii_case_changed_scalars",
                     "doc_nonascii_case_changed_scalars", "doc_nonascii_scalars", "map_sha256")]
    dictionaries = [("case", "rules", "raw_scope", "normalized_scope", "guarded", "unguarded",
                     "and_rules", "veto_rules", "raw_short_terms", "normalized_short_terms",
                     "raw_nonascii_terms", "normalized_nonascii_terms", "raw_case_changed_terms",
                     "raw_ascii_case_changed_terms", "raw_nonascii_case_changed_terms", "normalized_stable_terms",
                     "normalized_from_case_change", "rules_sha256", "docs_sha256")]
    fragments = [("panel", "length", "ordinal", "start_byte", "end_byte", "bytes", "sha256")]
    generated_paths = []

    for panel, ebook, _title, _author, _language, _first_pub_year in SPECS:
        paragraphs, source_hash = read_body(source_paths[ebook])
        cutoff = int(len(paragraphs) * 0.35)
        if cutoff < 20 or cutoff >= len(paragraphs):
            raise ValueError(f"invalid training/document split for {panel}")
        train, document_paragraphs = paragraphs[:cutoff], paragraphs[cutoff:]
        if set(train) & set(document_paragraphs):
            raise ValueError(f"paragraph overlap across train/document split in {panel}")
        docs_by_size, ranges_by_size = make_documents(document_paragraphs)
        raw_rank, norm_rank, raw_counts, norm_counts, norm_from_change = words_from_paragraphs(train, mapping)
        for length, docs in docs_by_size.items():
            if len(docs) != 12 or len(set(docs)) != 12:
                raise ValueError(f"bad {panel}/{length} document panel")
            for ordinal, (start, end) in enumerate(ranges_by_size[length]):
                fragment = docs[ordinal].encode("utf-8")
                fragments.append((panel, length, ordinal, start, end, len(fragment), sha(fragment)))
        train_hash = sha("\n".join(train))
        doc_partition_hash = sha("\n".join(document_paragraphs))
        stream_hash = sha(" ".join(document_paragraphs))
        selected_docs = [doc for group in docs_by_size.values() for doc in group]
        ascii_case_changes = sum(ch.isascii() and mapping.get(ch, ch) != ch for doc in selected_docs for ch in doc)
        nonascii_case_changes = sum(not ch.isascii() and mapping.get(ch, ch) != ch for doc in selected_docs for ch in doc)
        nonascii_scalars = sum(not ch.isascii() for doc in selected_docs for ch in doc)
        source_audit.append((panel, ebook, len(paragraphs), len(train), len(document_paragraphs),
                             train_hash, doc_partition_hash, stream_hash, ascii_case_changes,
                             nonascii_case_changes, nonascii_scalars, map_hash))

        plan_cells = []
        for length, _target, _tol in SIZES:
            docs = docs_by_size[length]
            for n in RULE_COUNTS:
                case = f"external/{panel}-{length}-r{n}"
                case_name = f"{panel}-{length}-r{n}"
                rules = make_rules(n, raw_rank, norm_rank)
                rules_file = external / f"{case_name}.rules"
                docs_file = external / f"{case_name}.docs"
                lines(rules_file, rules)
                lines(docs_file, docs)
                generated_paths.extend((rules_file, docs_file))
                indexes.append((case_name, "mixed", 12, n))
                stats = proof_case(rules, docs, mapping)
                caseproofs.append((case, 12, *stats))
                parsed_terms = []
                for rule in rules:
                    a, _op, b = re.split("([&~])", rule)
                    if a.startswith(r"\b"):
                        a = a[2:-2]
                    parsed_terms.append((a, b))
                raw_terms = [w for i, pair in enumerate(parsed_terms) if i % 2 == 0 for w in pair]
                normalized_terms = [w for i, pair in enumerate(parsed_terms) if i % 2 == 1 for w in pair]
                if any(w.translate(str.maketrans(mapping)) != w for w in normalized_terms):
                    raise ValueError(f"unstable normalized rule spelling in {case_name}")
                rule_scope_stats = {
                    "raw_scope": sum(i % 2 == 0 for i in range(n)),
                    "normalized_scope": sum(i % 2 == 1 for i in range(n)),
                    "guarded": sum(r.startswith(r"\b") for r in rules),
                    "unguarded": sum(not r.startswith(r"\b") for r in rules),
                    "and_rules": sum("&" in r for r in rules),
                    "veto_rules": sum("~" in r for r in rules),
                    "raw_short_terms": sum(len(w.encode()) <= 3 for w in raw_terms),
                    "normalized_short_terms": sum(len(w.encode()) <= 3 for w in normalized_terms),
                    "raw_nonascii_terms": sum(not w.isascii() for w in raw_terms),
                    "normalized_nonascii_terms": sum(not w.isascii() for w in normalized_terms),
                    "raw_case_changed_terms": sum(w.translate(str.maketrans(mapping)) != w for w in raw_terms),
                    "raw_ascii_case_changed_terms": sum(w.isascii() and w.translate(str.maketrans(mapping)) != w for w in raw_terms),
                    "raw_nonascii_case_changed_terms": sum(not w.isascii() and w.translate(str.maketrans(mapping)) != w for w in raw_terms),
                    "normalized_stable_terms": len(normalized_terms),
                    "normalized_from_case_change": sum(w in norm_from_change for w in normalized_terms),
                }
                dictionaries.append((case_name, n, *[rule_scope_stats[k] for k in
                    ("raw_scope", "normalized_scope", "guarded", "unguarded", "and_rules", "veto_rules",
                     "raw_short_terms", "normalized_short_terms", "raw_nonascii_terms", "normalized_nonascii_terms",
                     "raw_case_changed_terms", "raw_ascii_case_changed_terms", "raw_nonascii_case_changed_terms",
                     "normalized_stable_terms", "normalized_from_case_change")],
                    sha(rules_file.read_bytes()), sha(docs_file.read_bytes())))
                for api in APIS:
                    cell = case + "/" + api
                    expected.append((panel, cell, 12, stats[-1]))
                    plan_cells.append(cell)
        if len(plan_cells) != 72 or len(set(plan_cells)) != 72:
            raise ValueError(f"bad plan coverage for {panel}")
        plan_cells.sort(key=lambda cell: sha("books-order-v1\0" + cell))
        plan_path = plans / f"{panel}.txt"
        lines(plan_path, plan_cells)
        generated_paths.append(plan_path)

    if len(expected) != 217 or len(caseproofs) != 28 or len(indexes) != 27:
        raise ValueError("unexpected cell/case inventory")
    table(external / "index.tsv", indexes)
    table(out / "expected.tsv", expected)
    archived_expected = KIT / "expected.tsv"
    if archived_expected.exists():
        if archived_expected.read_bytes() != (out / "expected.tsv").read_bytes() and not refresh_expected:
            raise ValueError(f"generated proofs differ from archived kit table: {archived_expected}")
        if refresh_expected and archived_expected.read_bytes() != (out / "expected.tsv").read_bytes():
            archived_expected.write_bytes((out / "expected.tsv").read_bytes())
    else:
        archived_expected.write_bytes((out / "expected.tsv").read_bytes())
    generated_paths.append(external / "index.tsv")
    generated_paths.append(out / "expected.tsv")
    table(out / "source-audit.tsv", source_audit)
    table(out / "dictionaries.tsv", dictionaries)
    table(out / "fragments.tsv", fragments)
    table(out / "reference.tsv", caseproofs)
    generated_paths.extend((out / "source-audit.tsv", out / "dictionaries.tsv", out / "fragments.tsv", out / "reference.tsv"))

    sums = []
    for path in sorted(generated_paths):
        sums.append(f"{sha(path.read_bytes())}  {path.relative_to(out)}")
    lines(out / "generated.sha256", sums)
    print(f"Prepared 3 panels, 27 cases, 216 cells; each panel has 72 cells and 12 docs per case")
    print(f"Normalization map SHA-256: {map_hash}")
    print(f"Expected proof table: {KIT / 'expected.tsv'}")


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--sources", type=Path, default=DEFAULT_SOURCES)
    p.add_argument("--out", type=Path, default=DEFAULT_OUT)
    p.add_argument("--repo", type=Path, default=DEFAULT_REPO)
    p.add_argument("--refresh-expected", action="store_true",
                   help="explicitly update the archived proof registration after a reviewed generator change")
    args = p.parse_args()
    generate(args.sources.resolve(), args.out.resolve(), args.repo.resolve(), args.refresh_expected)


if __name__ == "__main__":
    main()
