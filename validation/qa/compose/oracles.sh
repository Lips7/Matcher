#!/bin/bash
set -euo pipefail
s=/workspace/scratch;C=$s/continuum;B=$s/batchlab;. "$s/tool-env"
log=$B/profile-on-checked16compose.json
L=$(python3 -c 'import json,sys;print(next(f for l in open(sys.argv[1]) if (r:=json.loads(l)).get("target",{}).get("name")=="matcher_rs" for f in r.get("filenames",[]) if f.endswith(".rlib")))' "$log")
sha256sum "$L"
"$C/oracle/run.sh" "$L"
"$C/unstable/run_mixed_oracle" "$log"
