import tempfile
import unittest
from pathlib import Path

import bench


class BenchTests(unittest.TestCase):
    def test_parse(self):
        header = "suite\tcase\tquery\tns\tproof\n"
        row = "matrix\thit\texists\t20\tabcd\n"
        self.assertEqual(bench.parse(header + row), {("matrix", "hit", "exists"): (20, "abcd")})
        self.assertEqual(bench.parse(header + row.replace("20", "20.25"))[("matrix", "hit", "exists")][0], 20.25)
        for invalid in (header, header + row * 2, header + row.replace("20", "0"),
                        header + row.replace("20", "nan"), header + row.replace("20", "inf")):
            with self.assertRaises(ValueError):
                bench.parse(invalid)

    def test_comparison_requires_matching_keys_and_proofs(self):
        key = ("matrix", "hit", "exists")
        prior = {key: (20, "abcd")}
        self.assertEqual(bench.compare({key: (10, "abcd")}, prior, True), {key: -50})
        self.assertEqual(bench.compare({key: (10, "other")}, prior, False), {})
        for rows in ({}, {key: (10, "other")}):
            with self.assertRaises(ValueError):
                bench.compare(rows, prior, True)

    def test_report_can_be_read_as_baseline(self):
        key = ("matrix", "hit", "heap_bytes")
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory) / "2026"
            out.mkdir()
            metadata = {"tier": "quick", "comparison": "New baseline."}
            bench.write_report(out, {key: (32, "abcd")}, {}, metadata)
            last, saved, rows = bench.previous(Path(directory))
            self.assertEqual((last, saved, rows), (out, metadata, {key: (32, "abcd")}))

    def test_selects_latest_compatible_workload(self):
        key = ("matrix", "hit", "exists")
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for stamp, workload in (("1", {"backend": "a"}), ("2", {"backend": "b"})):
                out = root / stamp
                out.mkdir()
                bench.write_report(out, {key: (10, "proof")}, {},
                                   {"tier": "quick", "comparison": "baseline", "workload": workload})
            self.assertEqual(bench.previous(root, {"backend": "a"})[0], root / "1")
            self.assertIsNone(bench.previous(root, {"backend": "c"})[0])


if __name__ == "__main__":
    unittest.main()
