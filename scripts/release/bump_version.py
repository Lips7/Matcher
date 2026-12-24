"""Check or update the Rust, Python and Java release versions together."""

import argparse
import datetime
import json
import os
import re
import subprocess
import sys
from pathlib import Path

NUMBER = r"(?:0|[1-9][0-9]*)"


def pep440(value: str) -> str:
    match = re.fullmatch(
        rf"({NUMBER}\.{NUMBER}\.{NUMBER})(?:-(alpha|beta|rc)\.({NUMBER}))?", value
    )
    if not match:
        sys.exit("Error: use X.Y.Z or X.Y.Z-{alpha,beta,rc}.N")
    base, stage, serial = match.groups()
    return base + (
        {"alpha": "a", "beta": "b", "rc": "rc"}[stage] + serial if stage else ""
    )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument(
        "--check",
        action="store_true",
        help="verify the workspace and optional v-prefixed tag",
    )
    modes.add_argument(
        "--dry-run", action="store_true", help="preview changes without writing files"
    )
    parser.add_argument("version", nargs="?", help="X.Y.Z or X.Y.Z-{alpha,beta,rc}.N")
    args = parser.parse_args()
    version = args.version
    if args.check:
        if version is not None:
            if not version.startswith("v") or version == "v":
                parser.error("expected v-prefixed tag")
            version = version[1:]
    elif not version:
        parser.error("a new version is required")

    os.chdir(Path(__file__).resolve().parents[2])
    cargo = Path("Cargo.toml").read_text()
    current_match = re.search(r'^version = "([^"]+)"$', cargo, re.MULTILINE)
    if not current_match:
        sys.exit("Error: workspace version missing")
    current = current_match[1]
    version = version or current
    python_version = pep440(version)
    if args.check and current != version:
        sys.exit(f"Error: tag v{version} does not match workspace {current}")
    if not args.check and current == version:
        sys.exit("Error: version is unchanged")
    changes: dict[str, str] = {}

    def replace(path: str, pattern: str, replacement: str) -> None:
        text = changes[path] if path in changes else Path(path).read_text()
        result, count = re.subn(pattern, replacement, text, flags=re.MULTILINE)
        if count != 1:
            sys.exit(f"Error: expected one match in {path}, found {count}")
        changes[path] = result

    def lock(path: str, name: str, old: str, new: str) -> None:
        prefix = f'[[package]]\nname = "{name}"\nversion = "'
        replace(path, rf'^{re.escape(prefix + old)}"$', f'{prefix}{new}"')

    old = re.escape(current)
    replace("Cargo.toml", rf'^version = "{old}"$', f'version = "{version}"')
    replace(
        "Cargo.toml", rf'^(matcher_rs = .*version = "){old}(".*)$', rf"\g<1>{version}\2"
    )

    metadata = ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"]
    workspace = json.loads(subprocess.check_output(metadata))
    for member in workspace["packages"]:
        lock("Cargo.lock", member["name"], current, version)
    lock("matcher_rs/fuzz/Cargo.lock", "matcher_rs", current, version)

    replace(
        "matcher_node/package.json",
        rf'^  "version": "{old}",$',
        f'  "version": "{version}",',
    )

    old_python = pep440(current)
    lock("matcher_py/uv.lock", "matcher-py", old_python, python_version)
    replace(
        "matcher_py/pyproject.toml",
        rf'^version = "{re.escape(old_python)}"$',
        f'version = "{python_version}"',
    )
    replace(
        "matcher_java/pom.xml",
        rf"(<artifactId>matcher</artifactId>\s*<version>){old}(</version>)",
        rf"\g<1>{version}\2",
    )

    replace(
        "matcher_java/README.md",
        rf"<version>{old}</version>",
        f"<version>{version}</version>",
    )

    # Package pages are rendered outside the checkout. Link to their release tag.
    base = "https://github.com/Lips7/Matcher/blob/v"
    for path in (
        "matcher_rs/README.md",
        "matcher_py/README.md",
        "matcher_py/pyproject.toml",
    ):
        text = changes[path] if path in changes else Path(path).read_text()
        tags = set(re.findall(re.escape(base) + r"([^/]+)/", text))
        if tags != {current}:
            sys.exit(f"Error: expected links to v{current} in {path}")
        changes[path] = text.replace(f"{base}{current}/", f"{base}{version}/")

    if args.check:
        print(f"Verified v{version} (Python {python_version})")
        return

    today = datetime.datetime.now(datetime.timezone.utc).astimezone().date()
    replace(
        "CHANGELOG.md",
        r"^## Unreleased[ \t]*$",
        f"## Unreleased\n\n## {version} - {today.isoformat()}",
    )

    print(f"Bumping {current} to {version} (Python {python_version})")
    for path, text in changes.items():
        print(f"{'Would update' if args.dry_run else 'Updating'} {path}")
        if not args.dry_run:
            Path(path).write_text(text)


if __name__ == "__main__":
    main()
