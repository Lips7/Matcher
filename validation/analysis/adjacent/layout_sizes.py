"""Read the four isolated type sizes for each target from inspect.sh output."""
import ast
from pathlib import Path

path = Path(__file__).resolve().parent
widths = {}
for line in (path / "layouts.txt").read_text().splitlines():
    if line == "WIDTHS:":
        target = previous
    if line.strip().startswith(".ascii"):
        raw = ast.literal_eval("b" + line.split(None, 1)[1])
        assert len(raw) == 4
        widths[target] = tuple(raw)
    previous = line
assert widths["x86_64-unknown-linux-gnu"] == widths["aarch64-unknown-linux-musl"]
