#!/usr/bin/env python3
"""Prepare a fresh held dataset from local inputs that match the pinned hashes."""
import argparse
import hashlib
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SOURCE = HERE / "source"
sys.path.insert(0, str(SOURCE))
import generate
import reference


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=generate.DEFAULT_REPO)
    parser.add_argument("--cache", type=Path, default=generate.DEFAULT_CACHE)
    parser.add_argument("--debroot", type=Path, default=Path("/"))
    parser.add_argument("--out", type=Path, required=True, help="new or empty output directory")
    args = parser.parse_args()
    out = args.out.resolve()
    if out.exists() and any(out.iterdir()):
        raise SystemExit(f"refusing to overwrite nonempty output directory: {out}")
    out.mkdir(parents=True, exist_ok=True)

    generate.generate(argparse.Namespace(
        repo=args.repo, cache=args.cache, debroot=args.debroot, out=out,
    ))
    reference.run(args.repo, out)
    for name in ("generated.sha256", "reference.tsv", "expected.tsv"):
        if (out / name).read_bytes() != (SOURCE / name).read_bytes():
            raise SystemExit(f"prepared {name} differs from the archived copy")
    for line in (SOURCE / "generated.sha256").read_text(encoding="utf-8").splitlines():
        digest, name = line.split("  ", 1)
        actual = hashlib.sha256((out / name).read_bytes()).hexdigest()
        if actual != digest:
            raise SystemExit(f"prepared file checksum mismatch: {name}")
    print(f"Prepared held dataset at {out / 'data'}")


if __name__ == "__main__":
    main()
