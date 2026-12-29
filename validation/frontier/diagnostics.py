"""Run on an otherwise unused checkout containing the bound (or compact) patch."""
import os, subprocess, sys
from pathlib import Path
root=Path(__file__).resolve().parent
src=Path('matcher_rs/src/compiler/frontier.rs')
tests=Path('matcher_rs/tests/unit/query/frontier.rs')
old_src=src.read_bytes()
old_tests=tests.read_bytes()
if b'fn long_start_oracle' in old_tests or b'fn footprint' in old_src:
    raise ValueError('expected an uninstrumented patched tree')
env=dict(os.environ,FRONTIER_PACKAGE=str(root))
if sys.argv[1:]:
    env['FRONTIER_DATA']=str(Path(sys.argv[1]).resolve())
try:
    src.write_bytes(old_src+b'\n'+(root/'footprint.rs').read_bytes())
    tests.write_bytes(old_tests+b'\n'+((root/'activation-compact.rs').read_bytes() if sys.argv[1:] else b'')+b'\n'+(root/'challenge.rs').read_bytes())
    subprocess.run(['cargo','test','--locked','-p','matcher_rs','--lib','query::frontier::tests::','--','--ignored','--nocapture'],env=env,check=True)
finally:
    tests.write_bytes(old_tests)
    src.write_bytes(old_src)
