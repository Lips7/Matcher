"""Recreate optional UD 2.16 data using Matcher tag archive/matcher-continuum."""
import argparse
from hashlib import sha256
import importlib.util
from pathlib import Path
from subprocess import check_output, run
import sys

TAG = "archive/matcher-continuum"
BASE = "c85ef090e29e47cbdfe22179c0081df82af07f73"


def prepare(repo, dest, existing):
    dest.mkdir(parents=True)
    # Reuse the pinned Latin, eight-script and unseen-language generators.
    paths = ["validation/kit", "validation/replay.py", "validation/plan/kit",
             "validation/plan/prepare.py", "validation/plan/bench.sha256",
             "validation/plan/ordinary.sha256", "validation/plan/solo.sha256",
             "validation/plan/veto.sha256", "validation/plan/plans",
             "validation/unstable/generate.py", "validation/unstable/language.py",
             "validation/unstable/novel.sha256", "validation/unstable/language.sha256"]
    run(["tar", "-x", "-C", dest], check=True,
        input=check_output(["git", "archive", TAG, *paths], cwd=repo))
    kit = dest / "validation"
    natural = dest / "rethink/third"
    unseen = kit / "main/unseen"
    if existing:
        for path in ("flow", "horizon", "rethink"):
            (dest / path).symlink_to(existing / path, target_is_directory=True)
        unseen.parent.mkdir()
        unseen.symlink_to(existing / "continuum/main/unseen", target_is_directory=True)
    else:
        run([sys.executable, "-B", kit / "plan/prepare.py", dest], check=True)
        spec = importlib.util.spec_from_file_location("previous", kit / "replay.py")
        previous = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(previous)
        for panel, directory in [("natural-other", natural), ("unseen", unseen)]:
            directory.mkdir(parents=True)
            previous.prepare(panel, directory, None)
        (dest / "rethink/mine").symlink_to(natural, target_is_directory=True)
    # Run the original expression generators in private output directories.
    unstable = kit / "unstable"
    (unstable / "plans").mkdir()
    mapping = "matcher_rs/process_map/NORMALIZE.txt"
    file = unstable / "tree" / mapping
    file.parent.mkdir(parents=True)
    file.write_bytes(check_output(["git", "show", f"{BASE}:{mapping}"], cwd=repo))
    generate = unstable / "generate.py"
    generate.write_text(generate.read_text().replace("Path('/workspace/scratch')", f"Path({str(dest)!r})"))
    for script, name in [("generate.py", "novel"), ("language.py", "language")]:
        manifest = unstable / f"{name}.sha256"
        expected = manifest.read_bytes()
        run([sys.executable, "-B", unstable / script], check=True)
        if manifest.read_bytes() != expected:
            raise ValueError(f"{name} fixtures differ from the original run")
        for row in expected.decode().splitlines():
            digest, rel = row.split()
            if sha256((unstable / name / "external" / rel).read_bytes()).hexdigest() != digest:
                raise ValueError(rel)
    print("Verified novel and language fixtures.")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("out", type=Path, help="new data directory")
    p.add_argument("--repo", type=Path, default=Path.cwd())
    p.add_argument("--existing", type=Path, help="reuse the original local scratch layout")
    a = p.parse_args()
    prepare(a.repo.resolve(), a.out.resolve(), a.existing.resolve() if a.existing else None)
