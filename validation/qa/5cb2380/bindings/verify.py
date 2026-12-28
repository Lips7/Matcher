"""Check the pinned worktree, freshly compiled dependencies and each binding test log."""

import hashlib
import re
import subprocess
from pathlib import Path

q = Path(__file__).resolve().parent
root = Path("/workspace/scratch/horizon/binding-check")
s = root.parent.parent
commit = "5cb23807817fb3ba8078e9910ded46e0efcd5763"


def git(*args):
    return subprocess.check_output(["git", "-C", root, *args], text=True).strip()


assert git("rev-parse", "HEAD") == commit
assert not git("status", "--porcelain")
print("Commit", commit)
print("Clean tracked files and no untracked source files")


def check_build(name, binding, count):
    text = (q / (name + ".log")).read_text()
    assert commit in text
    assert "CPU 2, nice 4, jobs=1" in text
    for crate in ["matcher_rs", binding]:
        assert text.count(f"Compiling {crate} v1.0.0 ({root / crate})") == count
    assert text.count("Finished `release` profile") == count
    print(binding, count, "fresh release builds")
    return text


java_build = check_build("java-build", "matcher_java", 1)
java = (q / "java.log").read_text()
assert "BUILD SUCCESS" in java
assert "Tests run: 26, Failures: 0, Errors: 0, Skipped: 0" in java
assert "<maven.compiler.release>17</maven.compiler.release>" in java
assert "major version: 61" in java
reports = root / "matcher_java/target/surefire-reports"
for test in ["TestContract", "TestMatcher"]:
    report = (reports / f"TEST-com.matcherjava.{test}.xml").read_text()
    assert (
        'name="java.library.path" value="/workspace/scratch/bind-java/release"'
        in report
    )
print("Java 17 release verified, 26 cases passed")


def checksum(file):
    value = hashlib.sha256(file.read_bytes()).hexdigest()
    print(value, file)
    return value


assert checksum(s / "bind-java/release/libmatcher_java.so") in java_build


def check_js(text, label):
    assert re.search(r"^\s*42 pass$", text, re.MULTILINE)
    assert re.search(r"^\s*0 fail$", text, re.MULTILINE)
    assert "pass 42" in text and "fail 0" in text
    for target in ["native", "wasm32-wasip1"]:
        assert text.count(f"(pass) {target} ") == 21
        assert text.count(f"✔ {target} ") == 21
    print(label, "Bun and Node each passed 21 native and 21 WASI cases")


node = check_build("node", "matcher_node", 3)
check_js(node, "Default")
dist = root / "matcher_node/dist"
assert checksum(dist / "matcher.linux-x64-gnu.node") in node
modules = ["matcher.wasm32-wasip1.wasm", "matcher.scalar.wasm"]
runs = (q / "wasm-releases.log").read_text().split("Verifying release ")[1:]
assert len(runs) == 2
values = []
for name, run in zip(modules, runs, strict=True):
    digest = checksum(dist / name)
    assert digest in node and run.startswith(name)
    for url in modules:
        assert f"{digest}  dist/{url}" in run
    values.append(digest)
    check_js(run, name)
assert len(set(values)) == 2
py = check_build("python", "matcher_py", 1)
assert "97 passed" in py and "collected 97 items" in py
lib = checksum(s / "architecture/bind-target/release/libmatcher_py.so")
assert lib in py
(installed,) = (root / "matcher_py/.venv/lib/python3.12/site-packages/matcher_py").glob(
    "*.so"
)
assert checksum(installed) == lib
print("Python 97 cases passed")
