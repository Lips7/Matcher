from pathlib import Path
import native_report
print("comparison left-p50 left-p90 right-p50 right-p90 disagreement-p90")
for path in sorted(Path("runs").glob("*.tsv")):
    clocks={}
    native_report.read(path,clocks=clocks)
    print(path.stem, *(f"{x:.4f}" for x in native_report.clock_summary(clocks)))
