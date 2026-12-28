"""Report independent changes per build or document from cost_model.py."""
import csv
import sys
from pathlib import Path

root = Path(sys.argv[1])
metrics = {
    "Ir": ["Ir"],
    "access": ["Dr", "Dw"],
    "branch": ["Bc", "Bi"],
    "mispredict": ["Bcm", "Bim"],
    "I1miss": ["I1mr"],
    "D1miss": ["D1mr", "D1mw"],
    "LLmiss": ["DLmr", "DLmw", "ILmr"],
}
with (root / "events.tsv").open() as src, (root / "changes.tsv").open("w") as dest:
    reader = csv.DictReader(src, delimiter="\t")
    writer = csv.writer(dest, delimiter="\t", lineterminator="\n")
    writer.writerow(["suite", "case", "query", "units", "Ir_pct", *["d_" + k for k in metrics]])
    for row in reader:
        n = int(row["units"])
        pct = 100 * (int(row["final_Ir"]) / int(row["base_Ir"]) - 1)
        deltas = [
            sum(int(row["final_" + k]) - int(row["base_" + k]) for k in fields) / n
            for fields in metrics.values()
        ]
        writer.writerow([row["suite"], row["case"], row["query"], n, f"{pct:.3f}",
                         *[f"{d:.4f}" for d in deltas]])
