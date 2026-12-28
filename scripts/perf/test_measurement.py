"""Check result validation, paired regression decisions and workload sampling."""

import contextlib
import io
import os
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

import bench
import bench_pair
import panel_ir
import profile_run


class MeasurementTests(unittest.TestCase):
    def test_fixed_work_requires_one_complete_dump_per_row(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            header = "suite\tcase\tquery\tunits\tproof\n"
            row = "matrix\ttiny-hit\tfind\t1\t11af\n"
            trace = (
                "desc: Trigger: --dump-after=suite::runner::trace_unit::<usize>\n"
                "events: Ir\nsummary: 4096\ntotals: 4096\n"
            )
            (out / "rows.tsv").write_text(header + row)
            (out / "events.1").write_text(trace)
            panel_ir.summarize(out, suite=True)
            self.assertIn(row.rstrip() + "\t4096", (out / "ir.tsv").read_text())
            (out / "events.1").write_text(trace.replace("totals: 4096", "totals: 3"))
            with self.assertRaises(ValueError):
                panel_ir.summarize(out, suite=True)
            (out / "events.1").write_text(trace)
            (out / "events.2").write_text(trace)
            with self.assertRaises(ValueError):
                panel_ir.summarize(out, suite=True)
            (out / "rows.tsv").write_text(header + row + row)
            with self.assertRaises(ValueError):
                panel_ir.summarize(out, suite=True)

    def test_workload_tracks_query_and_sample_overrides(self):
        with (
            patch.object(bench, "files", return_value=[Path("fixture")]),
            patch.object(bench, "digest", return_value="fixture"),
            patch.object(bench, "capture", return_value="test"),
            patch.object(bench, "cpu_model", return_value="test"),
            patch.dict(os.environ, clear=True),
        ):
            baseline = bench.workload("cargo")
            for key, value in (
                ("MATCHER_BENCH_QUERY", "find"),
                ("MATCHER_BENCH_SAMPLE_MS", "20"),
            ):
                with patch.dict(os.environ, {key: value}):
                    self.assertNotEqual(bench.workload("cargo"), baseline)

    def test_identical_binaries_warn_but_allow_aa(self):
        with tempfile.TemporaryDirectory() as tmp:
            a, b = Path(tmp) / "a", Path(tmp) / "b"
            a.write_bytes(b"same binary")
            b.write_bytes(a.read_bytes())
            blocks = [(0.0, 100.0, 0.0, [0.0, 0.0])] * 6
            with (
                patch("sys.argv", ["pair", str(a), str(b), "matrix/case"]),
                patch.object(
                    bench_pair,
                    "paired",
                    return_value={("matrix", "case", "find"): blocks},
                ) as paired,
                contextlib.redirect_stdout(io.StringIO()) as out,
                contextlib.redirect_stderr(io.StringIO()) as err,
            ):
                bench_pair.main()
            paired.assert_called_once_with(a, b, "matrix/case", "standard", None, None)
            self.assertIn("A/A noise check", err.getvalue())
            self.assertIn("matrix\tcase\tfind", out.getvalue())

    def test_samples_and_proofs(self):
        header = "\t".join(bench.FIELDS) + "\n"
        row = "matrix\tcase\tfind\t10\taabb\t[8, 9, 10, 11, 12]\n"
        rows = bench.parse(header + row)
        key = next(iter(rows))
        self.assertEqual(bench.noise(rows[key]), 10)
        self.assertEqual(bench.signal(key, rows, rows, {key: 5}), "uncertain")
        for bad in (
            row + row,
            row.replace("10, 11, 12", "10"),
            row.replace("10,", "50,"),
            row.replace("8,", "NaN,"),
        ):
            with self.assertRaises(ValueError):
                bench.parse(header + bad)
        with self.assertRaisesRegex(ValueError, "Proof changed"):
            bench.compare(rows, bench.parse(header + row.replace("aabb", "abcd")), True)
        with self.assertRaisesRegex(ValueError, "keys changed"):
            bench.compare({}, rows, True)
        self.assertEqual(bench.compare({}, rows, False), {})

    def test_report_round_trip_selects_latest_compatible_baseline(self):
        key = ("matrix", "case", "find")
        rows = {key: (10, "aabb", [8, 9, 10, 11, 12])}
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for stamp, backend in (("1", "a"), ("2", "a"), ("3", "b")):
                out = root / stamp
                out.mkdir()
                metadata = {
                    "tier": "quick",
                    "comparison": "baseline",
                    "workload": {"backend": backend},
                }
                bench.write_report(out, rows, {}, metadata)
            self.assertEqual(bench.previous(root), (root / "3", metadata, rows))
            last, saved, results = bench.previous(root, {"backend": "a"})
            self.assertEqual(last, root / "2")
            self.assertEqual(saved["workload"], {"backend": "a"})
            self.assertEqual(results, rows)
            self.assertIsNone(bench.previous(root, {"backend": "c"})[0])

    def test_calibration_uses_process_medians_and_checks_every_proof(self):
        key = ("matrix", "case", "find")
        runs = [{key: (x, "aabb", [x] * 5)} for x in [10, 8, 90, 9, 11]]
        reference = bench.calibrate(runs)
        self.assertEqual(reference[key], (10, "aabb", [10, 8, 90, 9, 11]))
        self.assertEqual(bench.noise(reference[key]), 10)
        with self.assertRaisesRegex(ValueError, "five"):
            bench.calibrate(runs[:4])
        runs[-1][key] = (11, "abcd", [11] * 5)
        with self.assertRaisesRegex(ValueError, "Proof changed"):
            bench.calibrate(runs)

    def test_pinned_reference_survives_ordinary_runs(self):
        key = ("matrix", "case", "find")
        rows = {key: (10, "aabb", [10] * 5)}
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for stamp in ("1", "2", "3", "4"):
                out = root / stamp
                out.mkdir()
                metadata = {
                    "tier": "standard",
                    "comparison": "baseline",
                    "workload": {"cpu": "b" if stamp == "4" else "a"},
                    "calibrated": stamp != "3",
                }
                bench.write_report(out, rows, {}, metadata)
            self.assertEqual(bench.previous(root, {"cpu": "a"})[0], root / "2")

    def test_screen_only_flags_disjoint_ranges(self):
        key = ("matrix", "case", "find")
        base = {key: (10, "aabb", [9, 10, 10, 10, 12])}
        for x, expected in [
            (12, "uncertain"),
            (13, "check slower"),
            (8, "check faster"),
        ]:
            rows = {key: (x, "aabb", [x] * 5)}
            self.assertEqual(
                bench.signal(key, rows, base, bench.compare(rows, base, True)), expected
            )

    def test_paired_counterbalances_and_preserves_sign(self):
        calls = []
        candidate = 110
        key = ("matrix", "case", "find")

        def run(binary, *args, **kwargs):
            name = binary.name
            calls.append(name)
            self.assertEqual(kwargs["env"]["MATCHER_BENCH_QUERY"], "find")
            self.assertEqual(kwargs["env"]["MATCHER_BENCH_SAMPLE_MS"], "40")
            value = 100 if name == "a" else candidate
            row = f"matrix\tcase\tfind\t{value}\taabb\t{[value] * 5}\n"
            return SimpleNamespace(stdout="\t".join(bench.FIELDS) + "\n" + row)

        with patch.object(bench_pair, "run", side_effect=run):
            blocks = bench_pair.paired(
                Path("a"), Path("b"), "matrix/case", "standard", "find", 40
            )
        self.assertEqual(calls, list("abbabaab" * 3))
        for delta, base, difference, gaps in blocks[key]:
            self.assertAlmostEqual(delta, 10)
            self.assertEqual((base, difference, gaps), (100, 10, [0, 0]))
        candidate = 90
        with patch.object(bench_pair, "run", side_effect=run):
            blocks = bench_pair.paired(
                Path("a"), Path("b"), "matrix/case", "standard", "find", 40
            )
        for delta, base, difference, gaps in blocks[key]:
            self.assertAlmostEqual(delta, -10)
            self.assertEqual((base, difference, gaps), (100, -10, [0, 0]))

    def test_pair_ignores_ambient_filters(self):
        env = {"MATCHER_BENCH_QUERY": "find", "MATCHER_BENCH_SAMPLE_MS": "20"}
        with (
            patch.dict(os.environ, env),
            patch.object(bench_pair, "run", side_effect=RuntimeError("stop")) as run,
            self.assertRaisesRegex(RuntimeError, "stop"),
        ):
            bench_pair.paired(Path("a"), Path("b"), "case", "standard")
        for key in env:
            self.assertNotIn(key, run.call_args.kwargs["env"])

    def test_pair_rejects_changed_proof_and_wrong_query(self):
        def output(proof, query="find"):
            return SimpleNamespace(
                stdout="\t".join(bench.FIELDS)
                + f"\nmatrix\tcase\t{query}\t10\t{proof}\t{[10] * 5}\n"
            )

        with (
            patch.object(
                bench_pair, "run", side_effect=[output("aabb"), output("abcd")]
            ),
            self.assertRaisesRegex(ValueError, "Proof changed"),
        ):
            bench_pair.paired(Path("a"), Path("b"), "case", "standard", "find")
        with (
            patch.object(bench_pair, "run", return_value=output("aabb", "is_match")),
            self.assertRaisesRegex(ValueError, "does not support focused"),
        ):
            bench_pair.paired(Path("a"), Path("b"), "case", "standard", "find")

    def test_noise_and_threshold_gate_regressions(self):
        key = ("matrix", "case", "find")
        blocks = [(6.0, 100.0, 6.0, [0.0, 0.0])] * 6
        with (
            patch("sys.argv", ["pair", "a", "b", "matrix/case", "--fail-above", "5"]),
            patch.object(bench_pair, "paired", return_value={key: blocks}),
            contextlib.redirect_stdout(io.StringIO()) as out,
        ):
            with self.assertRaisesRegex(SystemExit, "matrix/case/find"):
                bench_pair.main()
            blocks[2] = (5.0, 100.0, 5.0, [0.0, 0.0])
            bench_pair.main()
            blocks[:] = [(6.0, 100.0, 6.0, [9.0, 9.0])] * 6
            bench_pair.main()
            self.assertIn("uncertain", out.getvalue())

    def test_sample_window_excludes_setup_and_unrelated_threads(self):
        def thread(names, prefix, times, weights):
            return {
                "stringArray": names,
                "frameTable": {"func": [0, 1], "address": [0, 1]},
                "funcTable": {"resource": [-1, -1], "name": [0, 1]},
                "resourceTable": {},
                "stackTable": {"prefix": prefix, "frame": [0, 1]},
                "samples": {
                    "time": times,
                    "stack": [0, 1, 1],
                    "threadCPUDelta": weights,
                },
            }

        cpu = "<profile::Cpu as profile::runner::Profiler>::query"
        main = thread(["setup", cpu], [None, None], [0, 10, 20], [800, 4, 3])
        worker = thread(
            ["matcher_rs::batch", "scan"], [None, 0], [2, 15, 21], [90, 6, 90]
        )
        data = {"threads": [main, worker], "libs": []}
        syms = {"data": [], "string_table": []}
        leaves, inclusive, _ = profile_run.summarize(data, syms, "batch_find")
        self.assertEqual(dict(leaves), {cpu: 7})
        self.assertEqual(inclusive["matcher_rs::batch"], 0)
        with self.assertRaisesRegex(ValueError, "No symbolicated"):
            profile_run.summarize(data, syms, "build")
