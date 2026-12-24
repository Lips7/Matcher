"""Regression tests for the release version script."""

import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FILES = (
    "scripts/release/bump_version.py",
    "Cargo.toml",
    "Cargo.lock",
    "matcher_py/pyproject.toml",
    "matcher_py/uv.lock",
    "matcher_rs/fuzz/Cargo.lock",
    "matcher_node/package.json",
    "matcher_java/pom.xml",
    "matcher_java/README.md",
    "matcher_rs/README.md",
    "matcher_py/README.md",
    "CHANGELOG.md",
)
TAG_FILES = (
    "matcher_rs/README.md",
    "matcher_py/README.md",
    "matcher_py/pyproject.toml",
)


class BumpVersionTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for name in FILES:
            dest = self.root / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / name, dest)
        # Use real Cargo metadata without copying or building the source tree.
        for manifest in ROOT.glob("matcher_*/Cargo.toml"):
            member = self.root / manifest.parent.name
            (member / "src").mkdir(parents=True)
            (member / "src/lib.rs").touch()
            shutil.copy2(manifest, member)
        cargo_toml = (self.root / "Cargo.toml").read_text()
        self.version = next(
            line.split('"')[1]
            for line in cargo_toml.splitlines()
            if line.startswith("version = ")
        )

    def run_bump(self, *args):
        return subprocess.run(
            [sys.executable, "scripts/release/bump_version.py", *args],
            cwd=self.root,
            capture_output=True,
            text=True,
            check=False,
        )

    def snapshot(self):
        return {name: (self.root / name).read_bytes() for name in FILES}

    def test_dry_run_and_check_do_not_write(self):
        before = self.snapshot()
        for args in (
            ("--dry-run", "9.8.7-rc.2"),
            ("--check",),
            ("--check", f"v{self.version}"),
        ):
            result = self.run_bump(*args)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(self.snapshot(), before)

    def test_invalid_versions_and_tags_do_not_write(self):
        before = self.snapshot()
        for args in (
            ("09.8.7",),
            ("--check", "9.8.7"),
            ("--check", "v9.8.7"),
            ("--check", "v"),
            ("9.8.7-rc.02",),
        ):
            result = self.run_bump(*args)
            self.assertNotEqual(result.returncode, 0, args)
            self.assertEqual(self.snapshot(), before)

    def test_bad_lock_or_tag_link_does_not_write(self):
        for name in ("matcher_py/uv.lock", *TAG_FILES):
            path = self.root / name
            original = path.read_bytes()
            if name in TAG_FILES:
                path.write_text(
                    path.read_text().replace(f"/blob/v{self.version}/", "/blob/v0.0.0/")
                )
            else:
                path.write_text("invalid file\n")
            before = self.snapshot()
            result = self.run_bump("9.8.7-rc.2")
            self.assertNotEqual(result.returncode, 0, name)
            self.assertEqual(self.snapshot(), before)
            path.write_bytes(original)

    def test_versions_links_and_changelog(self):
        result = self.run_bump("9.8.7-rc.2")
        self.assertEqual(result.returncode, 0, result.stderr)
        for name in (
            "Cargo.toml",
            "Cargo.lock",
            "matcher_rs/fuzz/Cargo.lock",
            "matcher_node/package.json",
            "matcher_java/pom.xml",
            "matcher_java/README.md",
        ):
            self.assertIn("9.8.7-rc.2", (self.root / name).read_text())
        for name in ("matcher_py/pyproject.toml", "matcher_py/uv.lock"):
            self.assertIn('version = "9.8.7rc2"', (self.root / name).read_text())
        for name in TAG_FILES:
            text = (self.root / name).read_text()
            self.assertIn("https://github.com/Lips7/Matcher/blob/v9.8.7-rc.2/", text)
            self.assertNotIn(f"Matcher/blob/v{self.version}/", text)
        self.assertIn(
            "## Unreleased\n\n## 9.8.7-rc.2 - ",
            (self.root / "CHANGELOG.md").read_text(),
        )
        checked = self.run_bump("--check", "v9.8.7-rc.2")
        self.assertEqual(checked.returncode, 0, checked.stderr)


if __name__ == "__main__":
    unittest.main()
