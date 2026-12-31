"""Validate layout controls on synthetic nm and objdump output."""

import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import native_layout as layout


class LayoutTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name)
        self.address = {}
        for pad in layout.OFFSETS:
            path = self.folder / f"profile-{pad}"
            self.address[path] = 0x1000 + pad
            path.write_bytes(b"header" + bytes(pad) + b"body")
        mock = patch("native_layout.subprocess.check_output", side_effect=self.output)
        mock.start()
        self.addCleanup(mock.stop)

    def output(self, cmd, **kwargs):
        if cmd[0] == "objdump":
            return "  1 .text 00000040 00001000 00001000 000006 2**4\n"
        return (f"{self.address[cmd[-1]]:x} 4 t crate::walk<u8, u32>\n"
                "1000 4 t crate::walk<u16, u32>\n")

    def test_all_offsets_and_symbol_with_spaces(self):
        lines = layout.verify(self.folder, "walk<u8").splitlines()
        self.assertEqual([int(line.split("\t")[2]) for line in lines[1:]], [0, 16, 32, 48])

    def test_requires_one_text_symbol(self):
        for needle in ("walk", "missing"):
            with self.assertRaisesRegex(ValueError, "one text symbol"):
                layout.verify(self.folder, needle)

    def test_fails_if_linker_absorbs_padding(self):
        path = self.folder / "profile-16"
        self.address[path] -= 16
        path.write_bytes(b"headerbody")
        with self.assertRaisesRegex(ValueError, "at 0x1010"):
            layout.verify(self.folder, "walk<u8")

    def test_rejects_byte_change_and_truncation(self):
        for body in (b"bodx", b"bod"):
            (self.folder / "profile-48").write_bytes(b"header" + bytes(48) + body)
            with self.assertRaises(ValueError):
                layout.verify(self.folder, "walk<u8")

    def test_explicit_loop_range_records_exclusions(self):
        path = self.folder / "profile-16"
        path.write_bytes(b"header" + bytes(16) + b"xodx")
        with self.assertRaises(ValueError):
            layout.verify(self.folder, "walk<u8")
        rows = layout.verify(self.folder, "walk<u8", (1, 3)).splitlines()
        self.assertTrue(rows[0].endswith("verified_start\tverified_end"))
        self.assertTrue(all(line.endswith("\t1\t3") for line in rows[1:]))
        path.write_bytes(b"header" + bytes(16) + b"xoex")
        with self.assertRaises(ValueError):
            layout.verify(self.folder, "walk<u8", (1, 3))

    def test_range_must_be_nonempty_and_inside_symbol(self):
        for interval in ((-1, 2), (3, 2), (1, 1), (3, 5)):
            with self.assertRaisesRegex(ValueError, "invalid byte interval"):
                layout.verify(self.folder, "walk<u8", interval)
