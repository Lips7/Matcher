#!/usr/bin/env python3
"""Run exactly two existing external workers. Warmup and validation only."""
from pathlib import Path
import argparse, csv, hashlib, os, subprocess
from generate import HERE

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--workers", type=Path, default=Path("/workspace/scratch/batchlab"))
args = parser.parse_args()
with (HERE/"expected.tsv").open() as fp:
    cases = {row["cell"]:row for row in csv.DictReader(fp,delimiter="\t")}
with (HERE/"reference.tsv").open() as fp:
    refs = {row["case"]:row for row in csv.DictReader(fp,delimiter="\t")}
for worker, cell in [("ax-isolated","external/held-git-mix128/find_all_into"),
                     ("on-proof8","external/held-pyo-mix64/batch_match_ids")]:
    binary = args.workers/("profile-"+worker)
    case,method=cell.rsplit("/",1)
    env=dict(os.environ,MATCHER_BENCH_DATA=str(HERE/"data"),MATCHER_EXTERNAL_REPORT="1")
    run=subprocess.run([binary,case,method,"--paired"],input="0\n",text=True,capture_output=True,env=env,timeout=120)
    if run.returncode:
        raise RuntimeError(run.stderr)
    expected=cases[cell]
    result=expected["units_per_pass"]+" "+expected["proof"]
    stats=refs[case]
    pinned="\t".join([*case.split("/"),*(stats[k] for k in ("docs","bytes","matching_docs","hits","result_digest","rule_digest"))])
    assert run.stdout.splitlines()==["ready",result],(run.stdout,result)
    assert pinned in run.stderr.splitlines(),(run.stderr,pinned)
    print(worker,hashlib.sha256(binary.read_bytes()).hexdigest(),cell,result,"matched",sep="\t",flush=True)
