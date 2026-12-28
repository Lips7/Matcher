"""Compare explicit x86-64 stack subtractions at the relevant entry points."""
import re
import subprocess
import sys
from pathlib import Path

keys = ("visit_plain", "append_match_ids", "append_find_all", "match_ids_into", "find_all_into")
print("executable\tfunction\tstack_sub_bytes\tpage_steps\tcode_bytes")
for exe in sys.argv[1:]:
    symbols = subprocess.check_output(["nm", "-SC", exe], text=True)
    for line in symbols.splitlines():
        parts = line.split(maxsplit=3)
        if len(parts)!=4 or parts[2] not in ("t","T"):
            continue
        address, size, _, name = parts
        key = name.split("::")[-1]
        if key not in keys or "matcher_rs::" not in name:
            continue
        start = int(address,16)
        body = subprocess.check_output(["objdump","-d","--no-show-raw-insn",
            f"--start-address={start}", f"--stop-address={start+96}",exe], text=True)
        steps = [int(x,16) for x in re.findall(r"\bsub\s+\$0x([0-9a-f]+),%rsp",body)]
        print(Path(exe).name,key,sum(steps),steps.count(4096),int(size,16),sep="\t")
