"""Get each short or medium rule stack once per panel, retaining its first case name."""
from argparse import ArgumentParser
from pathlib import Path
from ast import parse, literal_eval, Assign

parser = ArgumentParser(description=__doc__)
parser.add_argument("--scratch", type=Path, default=Path("/workspace/scratch"))
args = parser.parse_args()
path = Path(__file__).resolve().parent
source = parse((path / "count.py").read_text())
roots = next(literal_eval(stmt.value) for stmt in source.body
             if isinstance(stmt, Assign) and getattr(stmt.targets[0], "id", None) == "roots")
for panel, root in roots.items():
    folder = args.scratch / root / "external"
    seen = set()
    for line in (folder / "index.tsv").read_text().splitlines():
        name, family, _, _ = line.split("\t")
        if family not in ("expression", "mixed") or "-long-" in name:
            continue
        rules = folder / (name + ".rules")
        key = family, rules.read_bytes()
        if key in seen:
            continue
        seen.add(key)
        group = panel
        if group in ("west", "confirm", "hold"):
            group = "logic" if family == "expression" else "western"
        print(group, panel + "-" + name, family, rules, sep="\t")
