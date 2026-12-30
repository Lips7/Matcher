"""Restore recorded worker identities after moving the study to a different path."""
from pathlib import Path
import argparse
import plan
from report import report

parser=argparse.ArgumentParser()
parser.add_argument('--out',type=Path,required=True)
args=parser.parse_args()
# The frozen kit indexes its manifest by absolute executable path even
# for offline reports. Resolve each key once from that exact manifest.
paths=[Path(row.split('  ',1)[1]) for row in (plan.HERE/'inputs.sha256').read_text().splitlines()]
for name,source in plan.BIN.items():
    original,=[p for p in paths if p.name==source.name and p.parent.name=='batchlab']
    plan.BIN[name]=original
report(args.out)
