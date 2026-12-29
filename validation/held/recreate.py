#!/usr/bin/env python3
"""Optionally recreate the registered proof tables from locally pinned inputs."""
import argparse
import sys
import tempfile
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
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="held-recreate-") as temp:
        out = Path(temp)
        generate.generate(argparse.Namespace(
            repo=args.repo, cache=args.cache, debroot=args.debroot, out=out,
        ))
        reference.run(args.repo, out)
        for name in ("generated.sha256", "reference.tsv", "expected.tsv"):
            if (out / name).read_bytes() != (SOURCE / name).read_bytes():
                raise SystemExit(f"recreated {name} differs from the archived copy")
    print("Pinned local sources reproduce the generated-file manifest and all 200 expected proofs.")


if __name__ == "__main__":
    main()
