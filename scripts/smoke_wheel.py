"""Run with python -I from matcher_py after building one release wheel."""

from pathlib import Path
import pickle
import subprocess
import sys


def main():
    wheel, = Path("dist").glob("*.whl")
    subprocess.run([sys.executable, "-m", "pip", "install", "--no-deps", "--force-reinstall", str(wheel)], check=True)
    from matcher_py import Matcher, Transform  # ty: ignore[unresolved-import]

    matcher = Matcher(b'{"5":{"42":"cat"}}')
    assert matcher.batch_find_any(["c-at", "dog"]) == [42, None]
    assert pickle.loads(pickle.dumps(matcher)).rule(42).transform == Transform.DELETE


if __name__ == "__main__":
    main()
