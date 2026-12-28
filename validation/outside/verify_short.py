"""Check the synthetic short-message probes against both external executables."""
import os
import sys
from pathlib import Path
from smoke import proof

os.environ["MATCHER_BENCH_DATA"] = str(Path(__file__).parent/"data")
print("suite\tcase\tdocs\tbytes\tmatching_docs\thits\tproof\tdictionary\tcomparison")
for line in (Path(__file__).parent/"data"/"external"/"index.tsv").read_text().splitlines():
    name = line.split("\t")[0]
    if name.startswith("probe-"):
        records = {proof(str(Path(exe).resolve()), "external/"+name, query)
                   for exe in sys.argv[1:] for query in ["batch_find_any","batch_is_match"]}
        assert len(records) == 1
        print(records.pop())
