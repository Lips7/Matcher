#!/bin/bash
set -euo pipefail
for name in on-ends10 on-mask rethink-lane-mask; do
    f="/workspace/scratch/batchlab/profile-$name"
    sha256sum "$f"
    read -r address size kind symbol < <(nm -CS --size-sort "$f" | grep 'PlainBlocks>::scan_block' | tail -1) || continue
    echo "$address $size $symbol"
    objdump -d --no-show-raw-insn --start-address="0x$address" --stop-address="$((0x$address + 0x$size))" "$f" |
      awk '$2 ~ /^(cmp|jb$|jae$|set|cmov|tzcnt|bsf|shr|shl|or|blsr|and|pmov)/ || ($2=="mov" && $3 ~ /,.*\(%rsp\)/) {print $1,$2,$3}'
done
