#!/bin/bash
set -euo pipefail
s=/workspace/scratch; . "$s/tool-env"; cd "$s/rethink"; export CARGO_TARGET_DIR=$s/join-target
D=$CARGO_TARGET_DIR/release/build
M=$(find "$D"/memchr -name 'libmemchr-*.rlib' -print -quit)
L=$(python3 -c 'import json;print(next(r["filenames"][0] for l in open("../batchlab/profile-rethink-direct.json") if (r:=json.loads(l)).get("target",{}).get("name")=="matcher_rs"))')
rustc +stable --edition=2024 -C opt-level=2 -L dependency="$(dirname "$M")" --extern matcher_rs="$L" -o mine/oracle third/oracle.rs
./mine/oracle
