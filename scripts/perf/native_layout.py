"""Relink one profile worker at four code offsets on x86-64 Linux.

This is a sensitivity check. Padding moves more than the named function.
Use the same bench sources, toolchain, linker and target for both revisions.
"""

import argparse
import hashlib
import platform
import shlex
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

OFFSETS = (0, 16, 32, 48)


def link(folder, cc, args):
    """Run while rustc's temporary objects still exist. Never edit those objects."""
    subprocess.run([cc, *args], check=True)
    if "-o" not in args:
        return
    output = args.index("-o") + 1
    shutil.copy2(args[output], folder / "profile-0")
    with tempfile.TemporaryDirectory() as tmp:
        obj = Path(tmp) / "pad.o"
        for pad in OFFSETS[1:]:
            # SHF_GNU_RETAIN keeps this uncalled section under --gc-sections.
            asm = ('.section .text.layout,"axR",@progbits\n'
                   f'.fill {pad},1,0x90\n.section .note.GNU-stack,"",@progbits\n')
            subprocess.run([cc, "-x", "assembler", "-c", "-o", obj, "-"],
                           input=asm, text=True, check=True)
            command = args.copy()
            command[output] = folder / f"profile-{pad}"
            subprocess.run([cc, obj, *command], check=True)


def symbol_info(binary, symbol):
    lines = subprocess.check_output(["nm", "-CS", "--defined-only", binary], text=True)
    found = []
    for line in lines.splitlines():
        fields = line.split(maxsplit=3)
        if len(fields) == 4 and fields[2] in ("T", "t") and symbol in fields[3]:
            found.append((int(fields[0], 16), int(fields[1], 16), fields[3]))
    if len(found) != 1:
        raise ValueError(f"{binary}: expected one text symbol containing {symbol!r}, got {len(found)}")
    address, size, name = found[0]
    headers = subprocess.check_output(["objdump", "-h", "-j", ".text", binary], text=True)
    row = next(line.split() for line in headers.splitlines() if " .text " in line)
    length, vma, _, offset = (int(x, 16) for x in row[2:6])
    if not (size > 0 and vma <= address and address + size <= vma + length):
        raise ValueError(f"{binary}: invalid .text range for {name}")
    with binary.open("rb") as f:
        f.seek(offset + address - vma)
        code = f.read(size)
    if len(code) != size:
        raise ValueError(f"{binary}: incomplete function body")
    return address, code, name


def verify(folder, symbol, code_range=None):
    start, code, name = symbol_info(folder / "profile-0", symbol)
    lo, hi = code_range if code_range is not None else (0, len(code))
    if not 0 <= lo < hi <= len(code):
        raise ValueError(f"invalid byte interval [{lo}, {hi}) for {len(code)}-byte symbol")
    rows = ["file\taddress\tmod64\tsize\tsha256\tsymbol"]
    if code_range is not None:
        rows[0] += "\tverified_start\tverified_end"
    for pad in OFFSETS:
        binary = folder / f"profile-{pad}"
        address, body, current = symbol_info(binary, symbol)
        if (address != start + pad or current != name or len(body) != len(code)
                or body[lo:hi] != code[lo:hi]):
            raise ValueError(f"{binary}: expected {name} at {start + pad:#x} with identical code in [{lo}, {hi})")
        digest = hashlib.sha256(binary.read_bytes()).hexdigest()
        rows.append(f"{binary.name}\t{address:#x}\t{address % 64}\t{len(body)}\t{digest}\t{name}")
        if code_range is not None:
            rows[-1] += f"\t{lo}\t{hi}"
    return "\n".join(rows) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path, help="new directory for linked workers")
    parser.add_argument("symbol", help="unique substring of a demangled nm -CS text symbol")
    parser.add_argument("--code-range", nargs=2, type=lambda x: int(x, 0), metavar=("START", "END"),
                        help="verify only symbol-relative bytes [START, END), e.g. a loop between relocations")
    args = parser.parse_args()
    if (sys.platform, platform.machine()) != ("linux", "x86_64"):
        parser.error("requires x86-64 Linux, a GNU-compatible cc, nm and objdump")
    folder = args.out.resolve()
    folder.mkdir(parents=True)
    with tempfile.TemporaryDirectory() as tmp:
        # The cc name selects rustc's driver mode. Apply it to this bench alone.
        wrapper = Path(tmp) / "cc"
        command = shlex.join([sys.executable, str(Path(__file__).resolve()), "--link", str(folder)])
        wrapper.write_text(f'#!/bin/sh\nexec {command} "$@"\n')
        wrapper.chmod(0o700)
        subprocess.run(["cargo", "rustc", "--locked", "--profile", "bench", "-p", "matcher_rs",
                        "--bench", "profile", "--", "-C", f"linker={wrapper}"], check=True)
    report = verify(folder, args.symbol, args.code_range)
    (folder / "layout.tsv").write_text(report)
    print(report, end="")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--link"]:
        link(Path(sys.argv[2]), "cc", sys.argv[3:])
    else:
        main()
