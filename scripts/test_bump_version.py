"""Regression tests for the release version bump script."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FILES = (
    "scripts/bump-version.sh",
    "Cargo.toml",
    "Cargo.lock",
    "matcher_py/pyproject.toml",
    "matcher_py/uv.lock",
    "matcher_rs/fuzz/Cargo.lock",
    "matcher_java/pom.xml",
    "matcher_java/README.md",
    "CHANGELOG.md",
)


class BumpVersionTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        for name in FILES:
            dest = self.root / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / name, dest)

    def run_bump(self, *args):
        return subprocess.run(
            ["bash", "scripts/bump-version.sh", *args],
            cwd=self.root, capture_output=True, text=True,
        )

    def snapshot(self):
        return {name: (self.root / name).read_bytes() for name in FILES}

    def test_dry_run(self):
        before = self.snapshot()
        result = self.run_bump("--dry-run", "9.8.7-rc.2")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.snapshot(), before)
        self.assertIn("matcher_py/uv.lock", result.stdout)

    def test_failure_does_not_write(self):
        lock = self.root / "matcher_py/uv.lock"
        lock.write_text("invalid lock\n")
        before = self.snapshot()
        self.assertNotEqual(self.run_bump("9.8.7-rc.2").returncode, 0)
        self.assertEqual(self.snapshot(), before)
        self.assertNotEqual(self.run_bump("09.8.7").returncode, 0)
        self.assertEqual(self.snapshot(), before)

    def test_versions_and_changelog(self):
        changelog = (self.root / "CHANGELOG.md").read_text()
        result = self.run_bump("9.8.7-rc.2")
        self.assertEqual(result.returncode, 0, result.stderr)
        for name in ("Cargo.toml", "Cargo.lock", "matcher_rs/fuzz/Cargo.lock",
                     "matcher_java/pom.xml", "matcher_java/README.md"):
            self.assertIn("9.8.7-rc.2", (self.root / name).read_text())
        for name in ("matcher_py/pyproject.toml", "matcher_py/uv.lock"):
            self.assertIn('version = "9.8.7rc2"', (self.root / name).read_text())
        lock = (self.root / "Cargo.lock").read_text()
        self.assertEqual(lock.count('version = "9.8.7-rc.2"'), 4)
        updated = (self.root / "CHANGELOG.md").read_text()
        self.assertIn("## Unreleased\n\n## 9.8.7-rc.2 - ", updated)
        self.assertIn(changelog.split("## Unreleased", 1)[1].strip(), updated)


if __name__ == "__main__":
    unittest.main()
