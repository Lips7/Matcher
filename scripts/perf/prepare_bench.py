"""Prepare reproducible benchmark inputs for offline runs."""

import argparse
import csv
import hashlib
import io
import json
import re
import tarfile
import tempfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "data"
CORPUS = DATA / "corpus"
OUT = ROOT / "target/bench-data"
BANK_REV = "9d081458ff52e53cf7e848f414e6e9344e4e6696"
BANK_HASH = {
    "train": "b06e26ac675513959a63135f11b94ea7786ed02da65db93a5650d8838cbc664b",
    "test": "d12d6e3bc4c3103966ae786dc435913c0c563dfa328f5a3646d0e62cfeeb474d",
}
MASSIVE_URL = "https://amazon-massive-nlu-dataset.s3.amazonaws.com/amazon-massive-dataset-1.1.tar.gz"
MASSIVE_HASH = "4cba5faa11c71437928e17cb1b9b3d8b8e727e7ea363a3a9a8045e19c0491577"
ZH_HASH = "992bf0bef3d678f08c27e514739bc851163e8f40f530bfb4d5970a2c24408ace"
LOCAL_HASH = {
    "dictionaries/jieba.txt": "4d5d0cabe0837659b2cb4ad903b8c33b8a37280626d789b0cff121780753a777",
    "dictionaries/dictionary.txt": "58e8fc21838d564a423bab8cc815b418b24200809cc8e820def364f727e2c3e5",
    "corpus/kubernetes-zh-cn.txt": "535d6d5ba13438f3d6ad75fa0ee80c2936579a5e4def6121d97be752a2517d50",
    "corpus/sherlock.txt": "9b9753740669ccd5b603f879c29793d4160cd0869a1f82e1d04f7313d6950184",
}
ZH_COUNTS = (128, 1024, 4096, 32768, 131072)
EN_COUNTS = (128, 1024, 4096, 16384, 32768)
SAMPLE_HASH = {
    "banking77-sample.csv": "2a6e24aed46f4b46122a7639085bd397cc1a09357adab004cb864c6fac90bd20",
    "massive-zh-cn-sample.csv": "9ee73496e587c355fbb0e46a82a940a8499834deb98abb919a411d6aa086c893",
}


def checked(raw, expected, name):
    actual = hashlib.sha256(raw).hexdigest()
    if actual != expected:
        raise ValueError(f"{name}: expected SHA-256 {expected}, got {actual}")
    return raw


def download(url, digest):
    with urllib.request.urlopen(url, timeout=90) as response:
        return checked(response.read(), digest, url)


def clean(text):
    return " ".join(text.split())


def rank(text):
    return hashlib.sha256(text.encode("utf-8")).digest()


def sample(rows, seen, count=256):
    """Round robin intents; stable hash order within each intent."""
    groups = {}
    for label, text in rows:
        text = clean(text)
        if text:
            groups.setdefault(label, set()).add(text)
    labels = sorted(groups, key=lambda label: (rank(label), label))
    groups = {
        label: sorted(groups[label], key=lambda text: (rank(label + "\0" + text), text))
        for label in labels
    }
    selected = []
    positions = dict.fromkeys(labels, 0)
    while len(selected) < count:
        added = False
        for label in labels:
            while positions[label] < len(groups[label]):
                text = groups[label][positions[label]]
                positions[label] += 1
                key = text.casefold()
                if key not in seen:
                    seen.add(key)
                    selected.append((label, text))
                    added = True
                    break
            if len(selected) == count:
                break
        if not added:
            raise ValueError(f"Only {len(selected)} distinct utterances available")
    return selected


def save_sample(name, splits):
    with (CORPUS / name).open("w", encoding="utf-8", newline="") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(("split", "intent", "text"))
        for split, rows in splits:
            writer.writerows((split, label, text) for label, text in rows)


def refresh_downloads():
    bank = {}
    for split in ("train", "test"):
        url = (
            "https://raw.githubusercontent.com/PolyAI-LDN/task-specific-datasets/"
            f"{BANK_REV}/banking_data/{split}.csv"
        )
        raw = download(url, BANK_HASH[split])
        bank[split] = [
            (row["category"], row["text"])
            for row in csv.DictReader(io.StringIO(raw.decode("utf-8-sig")))
        ]
    seen = set()
    save_sample(
        "banking77-sample.csv",
        [
            ("dev", sample(bank["train"], seen)),
            ("holdout", sample(bank["test"], seen)),
        ],
    )

    archive = download(MASSIVE_URL, MASSIVE_HASH)
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r:gz") as tar:
        member = tar.extractfile("1.1/data/zh-CN.jsonl")
        if member is None:
            raise ValueError("Missing MASSIVE zh-CN data")
        raw = checked(member.read(), ZH_HASH, "MASSIVE zh-CN")
    massive = {"dev": [], "test": []}
    for line in raw.decode("utf-8").splitlines():
        row = json.loads(line)
        if row["partition"] in massive:
            massive[row["partition"]].append((row["intent"], row["utt"]))
    seen = set()
    save_sample(
        "massive-zh-cn-sample.csv",
        [
            ("dev", sample(massive["dev"], seen)),
            ("holdout", sample(massive["test"], seen)),
        ],
    )


def read_sample(name):
    splits = {"dev": [], "holdout": []}
    seen = set()
    raw = checked((CORPUS / name).read_bytes(), SAMPLE_HASH[name], name)
    with io.StringIO(raw.decode("utf-8"), newline="") as src:
        for row in csv.DictReader(src):
            text = clean(row["text"])
            if not text or text.casefold() in seen:
                raise ValueError(f"{name}: empty or duplicate text")
            seen.add(text.casefold())
            splits[row["split"]].append(text)
    if any(len(rows) != 256 for rows in splits.values()):
        raise ValueError(f"{name}: expected 256 rows per split")
    return splits


def local_text(name):
    return checked((DATA / name).read_bytes(), LOCAL_HASH[name], name).decode("utf-8")


def passages(lines, size=8192):
    """Join consecutive whole lines, producing nonoverlapping passages."""
    chunks, current, length = [], [], 0
    for line in lines:
        line = clean(line)
        if not line:
            continue
        current.append(line)
        length += len(line.encode("utf-8")) + (len(current) > 1)
        if length >= size:
            chunks.append(" ".join(current))
            current, length = [], 0
    if len(chunks) < 16:
        raise ValueError("Not enough complete passages")
    return [chunks[(2 * i + 1) * len(chunks) // 32] for i in range(16)]


def write_lines(path, lines):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def prepare(out=OUT):
    bank = read_sample("banking77-sample.csv")
    chinese = read_sample("massive-zh-cn-sample.csv")
    zh_passages = local_text("corpus/kubernetes-zh-cn.txt").splitlines()
    en_lines = local_text("corpus/sherlock.txt").splitlines()
    start = next(
        i
        for i, line in enumerate(en_lines)
        if "*** START OF THIS PROJECT GUTENBERG EBOOK" in line
    )
    end = next(
        i
        for i, line in enumerate(en_lines)
        if "*** END OF THIS PROJECT GUTENBERG EBOOK" in line
    )
    if len(zh_passages) != 16 or any(len(row.encode()) < 8192 for row in zh_passages):
        raise ValueError("Expected 16 complete Chinese passages of at least 8 KiB")
    en_passages = passages(en_lines[start + 1 : end])
    for i, split in enumerate(("dev", "holdout")):
        write_lines(out / split / "bank.txt", bank[split])
        write_lines(out / split / "zh-short.txt", chinese[split])
        write_lines(out / split / "zh-long.txt", zh_passages[i::2])
        write_lines(out / split / "en-long.txt", en_passages[i::2])
    terms = sorted(
        {
            word
            for line in local_text("dictionaries/jieba.txt").splitlines()
            if len(word := line.strip()) >= 2
            and all("\u4e00" <= c <= "\u9fff" for c in word)
        }
    )
    english = sorted(
        {
            word
            for line in local_text("dictionaries/dictionary.txt").splitlines()
            if re.fullmatch(r"[a-z]{3,}", word := line.strip().lower())
        }
    )
    for language, words, counts in (
        ("zh", terms, ZH_COUNTS),
        ("en", english, EN_COUNTS),
    ):
        for count in counts:
            if count > len(words):
                raise ValueError(f"Not enough {language} terms")
            write_lines(
                out / f"{language}-{count}.txt",
                (words[i * len(words) // count] for i in range(count)),
            )


def verify():
    """Check split isolation, sizes, and byte-for-byte repeatability."""
    for name, count in (
        ("bank", 256),
        ("zh-short", 256),
        ("zh-long", 8),
        ("en-long", 8),
    ):
        splits = []
        for split in ("dev", "holdout"):
            lines = (
                (OUT / split / f"{name}.txt").read_text(encoding="utf-8").splitlines()
            )
            assert len(lines) == count and all(lines), (split, name)
            unique = {line.casefold() for line in lines}
            assert len(unique) == count, (split, name, "duplicates")
            splits.append(unique)
        assert splits[0].isdisjoint(splits[1]), (name, "split leakage")
    for count in ZH_COUNTS:
        lines = (OUT / f"zh-{count}.txt").read_text(encoding="utf-8").splitlines()
        assert len(lines) == len(set(lines)) == count
        assert all(
            len(word) >= 2 and all("\u4e00" <= c <= "\u9fff" for c in word)
            for word in lines
        )
    for count in EN_COUNTS:
        lines = (OUT / f"en-{count}.txt").read_text(encoding="utf-8").splitlines()
        assert len(lines) == len(set(lines)) == count
        assert all(re.fullmatch(r"[a-z]{3,}", word) for word in lines)
    with tempfile.TemporaryDirectory() as tmp:
        repeat = Path(tmp)
        prepare(repeat)
        for path in repeat.rglob("*.txt"):
            assert path.read_bytes() == (OUT / path.relative_to(repeat)).read_bytes(), (
                path
            )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--refresh-downloads",
        action="store_true",
        help="fetch and verify upstream sources",
    )
    parser.add_argument(
        "--verify", action="store_true", help="check split isolation and repeatability"
    )
    args = parser.parse_args()
    if args.refresh_downloads:
        refresh_downloads()
    prepare()
    if args.verify:
        verify()


if __name__ == "__main__":
    main()
