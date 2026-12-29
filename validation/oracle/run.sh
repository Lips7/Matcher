#!/usr/bin/env bash
set -euo pipefail
D=$(cd -- "$(dirname -- "$0")" && pwd)
S=${SCRATCH:-/workspace/scratch}
if [[ -f "$S/tool-env" ]];then . "$S/tool-env";fi
if (($# < 1 || $# > 2)); then echo "usage: $0 /path/to/libmatcher_rs.rlib [target-debug-or-release-dir]" >&2; exit 2; fi
rlib=$(realpath "$1")
if (($# == 2)); then target_root=$(realpath "$2"); else
  target_root=$(python3 - "$rlib" <<'PY'
from pathlib import Path
import sys
p=Path(sys.argv[1]).resolve()
print(next((q for q in p.parents if q.name in {'debug','release'}),p.parent))
PY
)
fi
tmp=$(mktemp -d)
trap 'rm -f "$tmp/oracle"; rmdir "$tmp"' EXIT
dirs=()
while IFS= read -r d; do dirs+=(-L "dependency=$d"); done < <(find "$target_root" -name '*.rlib' -printf '%h\n' | sort -u)
rustc +stable --edition=2024 -C opt-level=2 --extern "matcher_rs=$rlib" "${dirs[@]}" "$D/oracle.rs" -o "$tmp/oracle"
"$tmp/oracle"
