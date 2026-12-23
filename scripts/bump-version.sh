#!/usr/bin/env bash
set -euo pipefail

usage() {
    echo "Usage: $0 [--dry-run] <X.Y.Z[-{alpha,beta,rc}.N]> | --check [v<VERSION>]"
}

mode=update
if [[ ${1:-} == --dry-run ]]; then
    mode=preview
    shift
elif [[ ${1:-} == --check ]]; then
    mode=check
    shift
fi
if [[ ${1:-} == -h || ${1:-} == --help ]]; then
    usage
    exit 0
fi
if [[ $# != 1 && ! ( $mode == check && $# == 0 ) ]]; then
    usage >&2
    exit 1
fi

cd "$(dirname "$0")/.."
python3 - "${1:-}" "$mode" <<'PY'
import datetime
import json
import re
import subprocess
import sys
from pathlib import Path

version, mode = sys.argv[1:]
if mode == "check" and version:
    if not version.startswith("v") or version == "v":
        sys.exit("Error: expected v-prefixed tag")
    version = version[1:]
number = r"(?:0|[1-9][0-9]*)"
def pep440(value):
    match = re.fullmatch(rf"({number}\.{number}\.{number})(?:-(alpha|beta|rc)\.({number}))?", value)
    if not match:
        sys.exit("Error: use X.Y.Z or X.Y.Z-{alpha,beta,rc}.N")
    base, stage, serial = match.groups()
    return base + ({"alpha": "a", "beta": "b", "rc": "rc"}[stage] + serial if stage else "")

changes = {}

def read(path):
    return Path(path).read_text()

def replace_once(text, pattern, replacement, path):
    result, count = re.subn(pattern, replacement, text, flags=re.MULTILINE)
    if count != 1:
        sys.exit(f"Error: expected one match in {path}, found {count}")
    return result

cargo = read("Cargo.toml")
current_match = re.search(r'^version = "([^"]+)"$', cargo, re.MULTILINE)
if not current_match:
    sys.exit("Error: workspace version missing")
current = current_match[1]
version = version or current
python_version = pep440(version)
if mode == "check" and current != version:
    sys.exit(f"Error: tag v{version} does not match workspace {current}")
if mode != "check" and current == version:
    sys.exit("Error: version is unchanged")
changes["Cargo.toml"] = replace_once(cargo, rf'^version = "{re.escape(current)}"$',
    f'version = "{version}"', "Cargo.toml")
changes["Cargo.toml"] = replace_once(changes["Cargo.toml"],
    rf'^(matcher_rs = .*version = "){re.escape(current)}(".*)$',
    rf'\g<1>{version}\2', "Cargo.toml dependency")

lock = read("Cargo.lock")
workspace = json.loads(subprocess.check_output([
    "cargo", "metadata", "--locked", "--no-deps", "--format-version", "1",
]))
for member in workspace["packages"]:
    package = re.escape(member["name"])
    pattern = rf'(^\[\[package\]\]\nname = "{package}"\nversion = "){re.escape(current)}(")$'
    lock = replace_once(lock, pattern, rf'\g<1>{version}\2', "Cargo.lock")
changes["Cargo.lock"] = lock

path = "matcher_rs/fuzz/Cargo.lock"
pattern = rf'(^\[\[package\]\]\nname = "matcher_rs"\nversion = "){re.escape(current)}(")$'
changes[path] = replace_once(read(path), pattern, rf'\g<1>{version}\2', path)

path = "matcher_py/uv.lock"
old_python = pep440(current)
pattern = rf'(^\[\[package\]\]\nname = "matcher-py"\nversion = "){re.escape(old_python)}(")$'
changes[path] = replace_once(read(path), pattern, rf'\g<1>{python_version}\2', path)

path = "matcher_py/pyproject.toml"
changes[path] = replace_once(read(path), rf'^version = "{re.escape(old_python)}"$',
    f'version = "{python_version}"', path)
path = "matcher_java/pom.xml"
pattern = rf'(<artifactId>matcher_java</artifactId>\s*<version>){re.escape(current)}(</version>)'
changes[path] = replace_once(read(path), pattern, rf'\g<1>{version}\2', path)

# Package pages are rendered outside the checkout. Link to their release tag.
base = "https://github.com/Lips7/Matcher/blob/v"
for path in ("matcher_rs/README.md", "matcher_py/README.md", "matcher_py/pyproject.toml"):
    text = changes[path] if path in changes else read(path)
    tags = set(re.findall(re.escape(base) + r"([^/]+)/", text))
    if tags != {current}:
        sys.exit(f"Error: expected links to v{current} in {path}")
    changes[path] = text.replace(f"{base}{current}/", f"{base}{version}/")

if mode == "check":
    print(f"Verified v{version} (Python {python_version})")
    sys.exit(0)

path = "CHANGELOG.md"
text = read(path)
pattern = r'^## Unreleased[ \t]*$'
changes[path] = replace_once(text, pattern,
    f"## Unreleased\n\n## {version} - {datetime.date.today().isoformat()}", path)

print(f"Bumping {current} to {version} (Python {python_version})")
for path, text in changes.items():
    print(f"{'Would update' if mode == 'preview' else 'Updating'} {path}")
    if mode == "update":
        Path(path).write_text(text)
PY
