"""Check result validation, paired regression decisions and workload sampling."""

import contextlib
import io
import unittest
from unittest.mock import patch

import bench
import bench_pair
import profile_run


class MeasurementTests(unittest.TestCase):
    def test_samples_and_proofs(self):
        header = "\t".join(bench.FIELDS) + "\n"
        row = "matrix\tcase\tfind\t10\taabb\t[8, 9, 10, 11, 12]\n"
        rows = bench.parse(header + row)
        key = next(iter(rows))
        self.assertEqual(bench.noise(rows[key]), 10)
        self.assertEqual(bench.signal(key, rows, rows, {key: 5}), "uncertain")
        for bad in (row + row, row.replace("10, 11, 12", "10"), row.replace("10,", "50,"),
                    row.replace("8,", "NaN,")):
            with self.assertRaises(ValueError):
                bench.parse(header + bad)
        with self.assertRaisesRegex(ValueError, "Proof changed"):
            bench.compare(rows, bench.parse(header + row.replace("aabb", "abcd")), True)

    def test_fail_only_when_every_block_exceeds_threshold(self):
        samples = [6.0] * 6
        with patch("sys.argv", ["pair", "a", "b", "matrix/case", "--fail-above", "5"]), \
                patch.object(bench_pair, "paired", return_value={("matrix", "case", "find"): samples}), \
                patch.object(bench_pair, "configure_threads"), contextlib.redirect_stdout(io.StringIO()):
            with self.assertRaisesRegex(SystemExit, "matrix/case/find"):
                bench_pair.main()
            samples[2] = 5.0
            bench_pair.main()

    def test_sample_window_excludes_setup_and_preserves_worker_cpu(self):
        def thread(names, prefix, times, weights):
            return {"stringArray": names, "frameTable": {"func": [0, 1], "address": [0, 1]},
                    "funcTable": {"resource": [-1, -1], "name": [0, 1]}, "resourceTable": {},
                    "stackTable": {"prefix": prefix, "frame": [0, 1]},
                    "samples": {"time": times, "stack": [0, 1, 1], "threadCPUDelta": weights}}

        cpu = "<profile::Cpu as profile::runner::Profiler>::query"
        main = thread(["setup", cpu], [None, None], [0, 10, 20], [800, 4, 3])
        worker = thread(["matcher_rs::batch", "scan"], [None, 0], [2, 15, 21], [90, 6, 90])
        data = {"threads": [main, worker], "libs": []}
        syms = {"data": [], "string_table": []}
        leaves, inclusive, _ = profile_run.summarize(data, syms, "par_batch_find")
        self.assertEqual(dict(leaves), {cpu: 7, "scan": 6})
        self.assertEqual(inclusive["matcher_rs::batch"], 6)
        with self.assertRaisesRegex(ValueError, "No symbolicated"):
            profile_run.summarize(data, syms, "build")
