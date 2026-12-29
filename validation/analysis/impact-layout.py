"""Optional static ELF audit using the prior negative control. No native workers run."""
import csv
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "eleventh/negative-control"))
from audit import Binary, compare, suffix

visit = "<matcher_rs::search::InStartOrder>::visit::<usize>"
reference = Binary("views11")
old = reference.body(suffix)[1]
old_visit = reference.body(visit)[1]
variants = {"views11": "impacts", "impact13": "impacts", "full13": "translation",
            "batch13": "packets", "batchbudget13": "packets", "reuse13": "recheck"}
writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
writer.writerow("worker address size mod64 binding suffix_shape pc_diffs split_jne split_jmp visit_mod64 visit_size visit_shape visit_non_pc_differences binary_sha256".split())
for name, folder in variants.items():
    key = name if name != "views11" else "aa"
    image = Binary(name)
    for panel in ("natural-cjk", "natural-cjk-batch"):
        path = HERE / folder / "runs" / f"{panel}-{key}.digests"
        # Only inspect a completed timing panel's executable digest.
        if not path.with_suffix(".done").exists():
            assert name == "reuse13"
            continue
        assert path.read_text().splitlines()[1].split()[0] == image.digest
    meta, body = image.body(suffix)
    relation, diffs = compare(old, body)
    assert relation in ("identical", "disp_only")
    splits = []
    for ip, data, text, _ in body:
        offset = ip - body[0][0]
        if offset in (0x1bc, 0x23e):
            assert text.startswith("jne" if offset == 0x1bc else "jmp")
            splits.append(int(ip // 64 != (ip + len(data) - 1) // 64))
    assert len(splits) == 2
    info, code = image.body(visit)
    changes = [f"{hex(a[0]-old_visit[0][0])} {a[2]} -> {b[2]}" for a, b in zip(old_visit, code, strict=True)
               if compare([a], [b])[0] == "changed"]
    writer.writerow([name,meta[0],*meta[2:5],relation,len(diffs),*splits,info[3],info[2],
                     compare(old_visit, code)[0]," | ".join(changes),image.digest])
