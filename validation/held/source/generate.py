#!/usr/bin/env python3
"""Materialize the preselected non-UD holdout from pinned public files. Never run a worker."""
from collections import Counter
from pathlib import Path
import argparse
import csv
import hashlib
import io
import re
import struct
import tarfile

HERE = Path(__file__).resolve().parent
SOURCES = ("git", "gtk", "vim", "pyo", "jni")
APIS = ("is_match", "find", "match_ids_into", "find_all_into",
        "batch_is_match", "batch_find", "batch_match_ids", "batch_find_all")
PROFILES = (("raw64", 64), ("mix16", 16), ("mix64", 64), ("mix128", 128), ("control64", 64))
DEFAULT_CACHE = Path("/workspace/scratch/cargo/registry/cache/index.crates.io-1949cf8c6b5b557f")
DEFAULT_REPO = Path("/workspace/Matcher")


def sha(x):
    if isinstance(x, str):
        x = x.encode()
    return hashlib.sha256(x).hexdigest()


def pinned(repo, debroot, cache):
    materials = {}
    with (HERE/"sources.tsv").open(encoding="utf-8") as fp:
        for source in csv.DictReader(fp, delimiter="\t"):
            root = {"repo":repo, "deb":debroot, "crate":cache}[source["type"]]
            path = root / source["path"]
            b = path.read_bytes()
            if sha(b) != source["sha256"]:
                raise ValueError(f"Unexpected input bytes for {path}")
            materials[source["id"]] = b
    return materials


def records(source, blob):
    if source in ("git", "gtk"):
        # GNU MO table order. Skip header, plurals and missing translations.
        endian = {b"\xde\x12\x04\x95":"<", b"\x95\x04\x12\xde":">"}[blob[:4]]
        n, original, translated = struct.unpack_from(endian+"III", blob, 8)
        def item(base, i):
            size, start = struct.unpack_from(endian+"II", blob, base + 8*i)
            return blob[start:start+size].decode("utf-8")
        for i in range(n):
            key = item(original, i)
            if key and "\0" not in key:
                yield str(i), item(translated, i)
    elif source == "vim":
        # Each patch is a separate native paragraph, including all its fields.
        for paragraph in re.split(r"\n[ \t]*\n+", blob.decode("utf-8")):
            match = re.match(r"^Patch (\d+\.\d+\.\d+)\b", paragraph)
            if match:
                yield match[1], paragraph
    else:
        with tarfile.open(fileobj=io.BytesIO(blob), mode="r:gz") as archive:
            for m in sorted(archive, key=lambda m:m.name):
                if not m.isfile() or not m.name.endswith(".md"):
                    continue
                rel = m.name.split("/", 1)[1]
                folder = "guide/src/" if source == "pyo" else "docs/"
                if rel.startswith(folder) and rel != "guide/src/SUMMARY.md":
                    yield m.name, archive.extractfile(m).read().decode("utf-8")


def select(source, blob, rows):
    unique = {}
    for origin, raw in records(source, blob):
        # The external runner requires one line per document.
        text = re.sub(r"\r\n?|\n", " ", raw).strip(" \t")
        if text and any(c.isalpha() for c in text):
            assert "\0" not in text
            unique.setdefault(text, origin)
    keys = sorted(unique, key=lambda t:sha("held-v1\0"+source+"\0"+t))
    cut = len(keys)//2
    end = min(len(keys), cut+{"pyo":16,"jni":16}.get(source,256))
    for i,t in enumerate(keys):
        rows.append((source, i, unique[t], "train" if i<cut else "test" if i<end else "unused",
                     len(t.encode()),sha(t)))
    train, test = keys[:cut], keys[cut:end]
    assert train and test and not set(train).intersection(test)
    return train, test


def vocab(train, mapping):
    tf, df = Counter(), Counter()
    for text in train:
        words = [w for w in re.findall(r"[^\W\d_]+", text.translate(mapping))
                 if w.isalpha() and w.translate(mapping)==w]
        tf.update(words)
        df.update(set(words))
    rank = sorted(tf, key=lambda w:(-df[w], -tf[w], sha("held-term-v1\0"+w)))
    active = [w for w in rank if 4<=len(w.encode())<=64][:128]
    short = next(w for w in rank if len(w.encode())==3)
    assert len(active)==128 and len(set(active+[short]))==129
    return active, short, tf, df


def make_rules(words):
    # Every stable word is a positive operand once and a secondary operand
    # once, with opposite scope in mixed dictionaries. No match-rate filters.
    result = []
    for i,a in enumerate(words):
        b = words[(i+5)%len(words)]
        if i%3==0:
            a = r"\b"+a+r"\b"
        result.append(a+("~" if i%4 in (0,3) else "&")+b)
    return result


def table(path, rows):
    with path.open("w", encoding="utf-8", newline="") as fp:
        csv.writer(fp, delimiter="\t", lineterminator="\n").writerows(rows)


def lines(path, seq):
    path.write_bytes(("\n".join(seq)+"\n").encode())


def generate(args):
    inputs = pinned(args.repo, args.debroot, args.cache)
    mapping = str.maketrans(dict(line.split("\t",1)
                                 for line in inputs["map"].decode().splitlines()))
    out = args.out.resolve()
    external = out / "data/external"
    plans = out / "plans"
    for root in (external, plans):
        root.mkdir(parents=True,exist_ok=True)
    index = []
    splits = [("source","order","source_record","partition","bytes","sha256")]
    words_table = [("source","rank","term","bytes","train_df","train_tf")]
    census = [("source","train","test","bytes","min","median","max","nonascii","under128",
               "128to4095","atleast4096")]
    dictionaries = [("case","family","rules","distinct_terms","raw_rules","normalized_rules",
                     "guards","vetoes","bytes3","bytes4","bytes5to8","bytes9plus",
                     "nonascii_terms","max_chain","quads_width_eligible","rules_sha256","docs_sha256")]
    inventory = set()
    for source in SOURCES:
        train, test = select(source,inputs[source],splits)
        active, short, tf, df = vocab(train,mapping)
        for rank,w in enumerate(active+[short],1):
            words_table.append((source,rank if rank<=128 else "control",w,len(w.encode()),df[w],tf[w]))
        sizes = sorted(len(d.encode()) for d in test)
        census.append((source,len(train),len(test),sum(sizes),sizes[0],sizes[len(sizes)//2],sizes[-1],
                       sum(not d.isascii() for d in test),sum(n<128 for n in sizes),
                       sum(128<=n<4096 for n in sizes),sum(4096<=n for n in sizes)))
        panel = []
        for label,n in PROFILES:
            case = f"held-{source}-{label}"
            family = "expression" if label.startswith("raw") else "mixed"
            words = active[:n]
            if label=="control64":
                words[-1]=short
            rules = make_rules(words)
            assert len(set(words))==len(set(rules))==n
            index.append((case,family,len(test),n))
            rfile = external/(case+".rules")
            dfile = external/(case+".docs")
            lines(rfile,rules)
            lines(dfile,test)
            chain = Counter((((int.from_bytes(w.encode()[:4],"little")|0x20202020)
                               *0x9e3779b1)&0xffffffff)>>20 for w in words)
            widths = [len(w.encode()) for w in words]
            eligible = (16<=n<=512 and max(chain.values())<=16 and min(widths)>=4
                        and max(widths)<=64 and any(w[0].isascii() for w in words))
            assert eligible == (label!="control64")
            norm = n//2 if family=="mixed" else 0
            dictionaries.append((case,family,n,n,n-norm,norm,sum(r.startswith(r"\b") for r in rules),
                                 sum("~" in r for r in rules),widths.count(3),widths.count(4),
                                 sum(5<=k<=8 for k in widths),sum(9<=k for k in widths),
                                 sum(not w.isascii() for w in words),max(chain.values()),int(eligible),
                                 sha(rfile.read_bytes()),sha(dfile.read_bytes())))
            panel.extend("external/"+case+"/"+api for api in APIS)
        assert len(set(panel))==40 and inventory.isdisjoint(panel)
        inventory.update(panel)
        lines(plans/f"held-{source}.txt", sorted(panel,key=lambda cell:sha("held-order-v1\0"+cell)))
    assert len(inventory)==200
    table(external/"index.tsv",index)
    table(out/"splits.tsv",splits)
    table(out/"terms.tsv",words_table)
    table(out/"documents.tsv",census)
    table(out/"dictionaries.tsv",dictionaries)
    generated = [external/"index.tsv",out/"splits.tsv",out/"terms.tsv",out/"documents.tsv",
                 out/"dictionaries.tsv"] + sorted(plans.glob("held-*.txt"))
    generated += [external/(case+ext) for case,_,_,_ in index for ext in (".rules",".docs")]
    lines(out/"generated.sha256",(f"{sha(p.read_bytes())}  {p.relative_to(out)}" for p in sorted(generated)))
    print(f"{len(index)} cases, {len(inventory)} cells, {sum(row[2] for row in census[1:])} distinct source records")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo",type=Path,default=DEFAULT_REPO)
    parser.add_argument("--cache",type=Path,default=DEFAULT_CACHE)
    parser.add_argument("--debroot",type=Path,default=Path("/"))
    parser.add_argument("--out",type=Path,default=HERE)
    generate(parser.parse_args())

