"""Install one wheel into a clean environment and exercise its public interface."""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile
from pathlib import Path

SMOKE = r"""
import json
import pickle
from pathlib import Path
import matcher_py
from matcher_py import ExpressionRule, LiteralRule, Matcher, RuleInput, RuleKind, Transform

package = Path(matcher_py.__file__).parent
assert (package / "py.typed").is_file()
stub = (package / "__init__.pyi").read_text(encoding="utf8")
assert stub == Path("matcher_py/matcher_py.pyi").read_text(encoding="utf8")
rows = (
    ExpressionRule(id=0, transform=0, expression="a~a"),
    LiteralRule(id=0, transform=Transform.NORMALIZE | Transform.DIGIT, literal="⑴"),
)
for m in (Matcher.from_rules(rows), Matcher(json.dumps(rows).encode())):
    m = pickle.loads(pickle.dumps(m))
    assert m.rule(0).kind == RuleKind.LITERAL
    assert m.batch_find_any(("1", "x")) == [0, None]
    hit = m.find("中⑴")
    assert (hit.id, hit.start, hit.end) == (0, 3, 6)
"""


def main() -> None:
    directory = Path(sys.argv[1])
    wheels = list(directory.glob("*.whl"))
    if len(wheels) != 1:
        raise SystemExit(f"Expected exactly one wheel in {directory}, found {len(wheels)}")
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run([sys.executable, "-Im", "venv", tmp], check=True)
        python = Path(tmp) / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
        subprocess.run(
            [python, "-Im", "pip", "install", "--no-index", "--no-deps", wheels[0]],
            check=True,
        )
        subprocess.run([python, "-I", "-c", SMOKE], check=True)


if __name__ == "__main__":
    main()
