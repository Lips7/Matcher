"""Check comparison units, result contracts, pairing and self Ir attribution."""

import contextlib
import hashlib
import io
import math
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import native_pair
import native_report
import work


class FixedWorkTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.a, self.b = (Path(folder.name) / name for name in ("a", "b"))
        self.header = "suite\tcase\tquery\tunits\tproof\tIr\n"
        self.rows = [
            f"batch\tcase\t{q}\t16\tcafe\t160\n"
            for q in sorted(work.BATCH | {"batch_find_any"})
        ]
        self.a.write_text(self.header + "".join(self.rows))

    def test_alias_is_audited_once_outside_primary_contracts(self):
        self.b.write_text(
            self.header
            + "".join(reversed(self.rows)).replace(
                "find_any\t16\tcafe\t160", "find_any\t16\tcafe\t320"
            )
        )
        paired = work.compare(self.a, self.b)
        with contextlib.redirect_stdout(io.StringIO()) as output:
            work.report(paired, False)
        self.assertIn(
            "batch\tbatch\t4\t+0.00%\t+0.00%\t5\t0\t1\t+100.00%\tcase/batch_find_any\t+10.00",
            output.getvalue(),
        )

    def test_missing_duplicate_or_unpaired_observations(self):
        full = self.a.read_text()
        for invalid in (
            full.replace("cafe", "beef"),
            full.replace("\t16\t", "\t17\t"),
            full.replace("\t160\n", "\t0\n"),
            full + self.rows[0],
            self.header + "".join(self.rows[1:]),
        ):
            self.b.write_text(invalid)
            with self.assertRaises(ValueError):
                work.compare(self.a, self.b)
        with self.assertRaises(ValueError):
            work.compare(self.b, self.b)

    def test_held_panel_and_repeat_count(self):
        data = "group\tsource\tapi\tdocs\trepeat\tsignature\tIr\n" + "".join(
            f"both\t{source}\t{api}\t8\t3\tab\t240\n"
            for source in ["meal", "request"]
            for api in work.SERIAL | {"find_any"}
        )
        self.a.write_text(data)
        paired = work.compare(self.a, self.a, held_panel=True)
        for suite in ["panel-held", "panel-control"]:
            self.assertEqual([r.units for r in paired[suite, "serial"]], [24] * 5)
        self.b.write_text(data.replace("\t8\t3", "\t12\t2"))
        with self.assertRaises(ValueError):
            work.compare(self.a, self.b)

    def test_exclude_called_work_and_resolve_compressed_symbols(self):
        self.a.write_text(
            "fn=(1) root\n0 8\ncfn=(2) leaf\ncalls=2 0\n* 90\n+2 2\nfn=(2)\n1 90\n"
        )
        self.assertEqual(work.self_costs(self.a, 100), {"root": 10, "leaf": 90})
        with self.assertRaises(ValueError):
            work.self_costs(self.a, 190)

    def test_separate_unsymbolized_library_and_program_costs(self):
        self.a.write_text(
            "ob=(1) suite\nfn=(1) 0x123\n0 2\ncob=(4) /lib/libc.so.6\n"
            "cfn=(5) 0xabcdef\ncalls=1 0\n0 7\n0 1\nob=(4)\nfn=(5)\n0 7\n"
        )
        self.assertEqual(work.self_costs(self.a, 10), {"???": 3, "??? (libc.so.6)": 7})

    def test_matching_build_only_files_are_incomplete(self):
        self.a.write_text(self.header + "matrix\tcase\tbuild\t1\tcafe\t160\n")
        with self.assertRaises(ValueError):
            work.compare(self.a, self.a)


class NativeWorkTests(unittest.TestCase):
    def test_both_orders_compare_equal_passes_per_side(self):
        rows = [
            (block, slot, side, 50 if side else 100, 20 if side else 80)
            for block, order in enumerate(((0, 1, 1, 0), (1, 0, 0, 1)))
            for slot, side in enumerate(order)
        ]
        self.assertEqual(list(native_pair.ratios(rows, 3)), [0.5, 0.5])
        self.assertEqual(list(native_pair.ratios(rows, 4)), [0.25, 0.25])
        self.assertEqual(native_pair.sample_scale(rows, 5), (20, 10, 0.8))

    def test_cpu_scale_preserves_units_and_wall_stalls(self):
        rows = [
            (0, i, i % 2, 100, 300 if i >= 8 else 100) for i in range(10)
        ]
        self.assertEqual(native_pair.sample_scale(rows, 4), (25, 25, 3))
        rows[-1] = (0, 9, 1, 100, 100)
        self.assertEqual(native_pair.sample_scale(rows, 4), (25, 25, 1))

    def test_calibrate_uses_fastest_side(self):
        workers = [(lambda n: (4 * n, 7 * n), None), (lambda n: (2 * n, 6 * n), None)]
        self.assertEqual(native_pair.calibrate(workers, 1000), 500)

    def test_chunk_queries_keep_the_same_batch_contract_and_size(self):
        self.assertEqual(native_pair.queries("find"), ("find", "find"))
        self.assertEqual(
            native_pair.queries("batch_find@rows,batch:17"),
            ("batch_find@rows:17", "batch_find@batch:17"),
        )
        for selector in ("find@rows,batch:8", "batch_find@rows,batch:0", "batch_find@rows:8"):
            with self.assertRaises(ValueError):
                native_pair.queries(selector)


class NativeReportTests(unittest.TestCase):
    @staticmethod
    def write_reference(path, a=8, b=12, wall=(10000, 10000)):
        rows = ["cell cpu passes units_per_pass proof block slot side cpu_ns wall_ns pair"]
        for pair, order in enumerate(("0110", "1001")):
            for i, side in enumerate(order):
                cost = (a, b)[int(side)] * (1 + pair)
                rows.append(f"s/c/batch_find@rows,rows:8 2 {pair+1} 23 abc {pair} {i} "
                            f"{side} {cost} {wall[int(side)]} {pair}")
        path.write_text("\n".join(rows).replace(" ", "\t") + "\n")

    @staticmethod
    def tag_binaries(path, base, candidate):
        lines = path.read_text().splitlines()
        path.write_text(lines[0] + "\tbase_sha256\tcandidate_sha256\n" +
                        "".join(f"{r}\t{base}\t{candidate}\n" for r in lines[1:]))

    def test_swapped_runs_orient_both_costs_and_weight_by_original_cpu(self):
        with tempfile.TemporaryDirectory() as tmp:
            a, b = Path(tmp) / "ab", Path(tmp) / "ba"
            self.write_reference(a, 8, 4)
            self.write_reference(b, 20, 32, wall=(9, 4))
            self.tag_binaries(a, "a", "b")
            self.tag_binaries(b, "a", "b")
            with self.assertRaisesRegex(ValueError, "opposite orders"):
                native_report.swapped_runs(a, b)
            b.write_text(b.read_text().replace("\ta\tb\n", "\tb\ta\n"))
            samples, weights = native_report.swapped_runs(a, b)
            self.assertEqual(next(iter(weights.values())), (23, (16, 16)))
            cpu, wall, _, _ = native_report.cost_mix(samples, weights, replay=False)
            self.assertAlmostEqual(cpu, math.sqrt(0.5 * 20 / 32) - 1)
            self.assertAlmostEqual(wall, 0.5)

    def test_order_counts_separate_clocks_and_keep_ties_unresolved(self):
        group = {
            "a": [(-1, 1), (-2, 2)],
            "b": [(1, -1), (2, 1)],
            "c": [(-2, 1), (1, 1)],
            "d": [(0, -2), (-1, 0)],
        }
        self.assertEqual(native_report.order_counts(group, 0), (1, 1, 2))
        self.assertEqual(native_report.order_counts(group, 1), (0, 2, 2))

    def test_swapped_files_must_start_with_selected_baseline(self):
        with tempfile.TemporaryDirectory() as tmp:
            a, b, binary = (Path(tmp) / name for name in ("ab", "ba", "base"))
            binary.write_bytes(b"")
            digest = hashlib.sha256(b"").hexdigest()
            self.write_reference(a)
            self.write_reference(b, 12, 8)
            self.tag_binaries(a, digest, "new")
            self.tag_binaries(b, "new", digest)
            native_report.swapped_runs(a, b, baseline=binary)
            with self.assertRaisesRegex(ValueError, "requested baseline"):
                native_report.swapped_runs(b, a, baseline=binary)

    def test_swapped_runs_require_distinct_inputs_and_matching_contracts(self):
        with tempfile.TemporaryDirectory() as tmp:
            a, b = Path(tmp) / "ab", Path(tmp) / "ba"
            self.write_reference(a)
            for old, new in (("abc", "abc"), ("abc", "xyz"), ("rows,rows", "batch,batch")):
                b.write_text(a.read_text().replace(old, new))
                with self.assertRaises(ValueError):
                    native_report.swapped_runs(a, b)

    def test_chunk_contract_parses_only_the_api(self):
        self.assertEqual(native_report.query_contract("s/id@2/find"), ("s/id@2/find", ""))
        self.assertEqual(native_report.query_contract("s/id@2/batch_find@rows,batch:8"),
                         ("s/id@2/batch_find", "8"))
        for malformed in ("find@rows,rows:8", "batch_find@rows,rows:",
                          "batch_find@rows,rows:0", "batch_find@,:8", "batch_find@rows:8",
                          "batch_find@rows,rows@rows:8"):
            with self.subTest(malformed=malformed), self.assertRaises(ValueError):
                native_report.query_contract("s/c/" + malformed)

    def test_fixed_weights_use_worker_medians_before_pooling(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "ref"
            self.write_reference(path)
            # Two visits for each worker. The worker medians are 5, 50,
            # 5 and 50. Pooling all visits first would give 5.
            rows = path.read_text().splitlines()
            for i, row in enumerate(rows[1:]):
                fields = row.split("\t")
                fields[8] = str([5, 5, 95, 5, 5, 5, 5, 95][i] * int(fields[2]))
                rows[i + 1] = "\t".join(fields)
            path.write_text("\n".join(rows) + "\n")
            plan = {}
            samples = native_report.read(path, plan=plan)
            weights = native_report.fixed_weights([path], samples, plan)
            self.assertEqual(weights[next(iter(samples))], (23, (27.5, 27.5)))

    def test_fixed_mix_is_symmetric_and_ignores_repeated_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            a, b, copy = (Path(tmp) / n for n in ("a", "b", "copy"))
            self.write_reference(a)
            self.write_reference(b, 32, 24)
            copy.write_bytes(a.read_bytes())
            plan = {}
            samples = native_report.read(a, plan=plan)
            cell, = samples
            self.assertEqual(native_report.fixed_weights([a], samples, plan),
                             {cell: (23, (10, 10))})
            self.assertEqual(native_report.fixed_weights([a, b, copy], samples, plan),
                             {cell: (23, (19, 19))})
            self.write_reference(copy, 12, 8)
            self.assertEqual(native_report.fixed_weights([copy], samples, plan),
                             {cell: (23, (10, 10))})

    def test_invalid_weights_do_not_publish_a_partial_reference_plan(self):
        with tempfile.TemporaryDirectory() as tmp:
            aa, ab, weights, plan = (Path(tmp) / n for n in ("aa", "ab", "weights", "plan"))
            self.write_reference(aa)
            text = aa.read_text()
            ab.write_text(text.replace("rows,rows", "rows,batch"))
            weights.write_text(text.replace("abc", "bad"))
            args = ["report", str(ab), "--control", str(aa), "--weights-from", str(weights),
                    "--references", str(plan)]
            output = io.StringIO()
            with patch("sys.argv", args), contextlib.redirect_stdout(output):
                with self.assertRaisesRegex(ValueError, "workload"):
                    native_report.main()
            self.assertFalse(plan.exists())
            self.assertEqual(output.getvalue(), "")

    def test_fixed_mix_checks_proofs_units_layout_and_chunk_size(self):
        with tempfile.TemporaryDirectory() as tmp:
            ref, trial = (Path(tmp) / n for n in ("ref", "trial"))
            self.write_reference(ref)
            trial.write_text(ref.read_text().replace("rows,rows", "rows,batch"))
            plan = {}
            samples = native_report.read(trial, plan=plan)
            weights = native_report.fixed_weights([ref], samples, plan)
            self.assertEqual(weights, {"s/c/batch_find@rows,batch:8": (23, (10, 10))})
            with self.assertRaisesRegex(ValueError, "identical modes"):
                native_report.fixed_weights([trial], samples, plan)
            text = ref.read_text()
            for previous, different in (("abc", "def"), ("23", "22"), (":8", ":7"),
                                        ("\t2\t1\t", "\t4\t1\t")):
                with self.subTest(field=previous), self.assertRaises(ValueError):
                    ref.write_text(text.replace(previous, different))
                    native_report.fixed_weights([ref], samples, plan)
            with self.assertRaisesRegex(ValueError, "ambiguous"):
                native_report.fixed_weights([trial], list(samples) +
                                            ["s/c/batch_find@batch,batch:8"], plan)

    def test_clock_factors_keep_block_sides_and_original_costs(self):
        rows = ["cell cpu passes units_per_pass proof block slot side cpu_ns wall_ns pair"]
        for block, order in enumerate(("0110", "1001")):
            for i, side in enumerate(order):
                clocks = "100 150" if side == "0" else "50 150"
                rows.append(f"s/c/q 2 4 17 9abc {block} {i} {side} {clocks} 0")
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "paired.tsv"
            path.write_text("\n".join(rows).replace(" ", "\t") + "\n")
            clocks = {}
            samples = native_report.read(path, clocks=clocks)
            self.assertEqual(samples, native_report.read(path))
            self.assertEqual(samples["s/c/q"], [(math.log(0.5), 0)])
            for got, want in zip(native_report.clock_summary(clocks), (1.5, 1.5, 3, 3, 2)):
                self.assertAlmostEqual(got, want)

    def test_clock_disagreement_is_symmetric_and_resists_one_slow_pair(self):
        slow = math.log(4)
        clocks = {"a": [(0, 0, 0), (slow, 0, -slow), (0, 0, 0)]}
        self.assertEqual(native_report.clock_summary(clocks), (1, 1, 1, 1, 1))
        clocks["b"] = [(slow, 0, -slow)]
        self.assertEqual(native_report.clock_summary(clocks), (2, 4, 1, 1, 4))


    def test_reference_requires_a_clear_pilot_win_for_rows(self):
        pilot = {
            "s/a/batch_find@rows,batch:8": [(0.2, 0.3), (0.3, 0.2)],
            "s/b/batch_find@rows,batch:8": [(0.2, 0.3), (0.3, 0.09)],
            "s/c/batch_find@rows,batch:8": [(-0.2, -0.3), (-0.3, -0.2)],
        }
        control = {key.replace("rows,batch", "rows,rows"): [(0.1, 0.1)] * 2 for key in pilot}
        self.assertEqual(native_report.references(control, pilot), [
            ("s/a/batch_find@rows,rows:8", "s/a/batch_find@rows,batch:8"),
            ("s/b/batch_find@batch,batch:8", "s/b/batch_find@batch,batch:8"),
            ("s/c/batch_find@batch,batch:8", "s/c/batch_find@batch,batch:8"),
        ])
        with self.assertRaises(ValueError):
            native_report.references(pilot, pilot)
        with self.assertRaises(ValueError):
            native_report.references(control, control)
        with self.assertRaises(ValueError):
            native_report.references(control, {k: v[:1] for k, v in pilot.items()})

    def test_aliases_do_not_outweigh_another_fixture(self):
        cells = {"suite/a/one": [(-1, -1)], "suite/a/two": [(-1, -1)],
                 "suite/b/one": [(1, 1)]}
        self.assertEqual(native_report.summarize(cells, (0, 0)), (2, 3, 0, 0, 2, 1))
        self.assertEqual(native_report.drift(cells), (1, 1))

    def test_total_cost_accounts_for_units_and_aliases(self):
        half = math.log(0.5)
        cells = {"s/a/one": [(half, 0)], "s/a/two": [(half, 0)],
                 "s/b/one": [(-half, half)]}
        costs = {"s/a/one": (10, (100, 200)), "s/a/two": (10, (100, 200)),
                 "s/b/one": (1, (30, 60))}
        cpu, wall, name, share = native_report.cost_mix(cells, costs, replay=False)
        self.assertAlmostEqual(cpu, 25 / 40)
        self.assertAlmostEqual(wall, -30 / 80)
        self.assertEqual((name, share), ("s/b", 0.75))
        cpu, wall, name, share = native_report.cost_mix(cells, costs, replay=True)
        self.assertAlmostEqual(cpu, -20 / 130)
        self.assertAlmostEqual(wall, -30 / 260)
        self.assertEqual((name, share), ("s/a", 100 / 130))

    def test_reference_cost_is_per_pass_and_respects_block_order(self):
        header = "cell cpu passes units_per_pass proof block slot side cpu_ns wall_ns pair\n"
        rows = [f"s/c/q 2 {passes} 17 9abc {block} {i} {side} {n} {2*n} 0\n"
                for block, passes, order in [(0, 2, "0110"), (1, 4, "1001")]
                for i, side in enumerate(order)
                for n in [passes * (10 if side == "0" else 15)]]
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "samples.tsv"
            path.write_text((header + "".join(rows)).replace(" ", "\t"))
            costs = {}
            samples = native_report.read(path, baselines=costs)
            self.assertEqual(costs, {"s/c/q": (17, (10, 20))})
            self.assertAlmostEqual(native_report.cost_mix(samples, costs, replay=True)[0], 0.5)

    def test_both_clocks_and_all_pairs_have_to_agree(self):
        cells = {"suite/a/query": [(-1, -1), (-1, 0.3)], "suite/b/query": [(1, 0.1)]}
        self.assertEqual(native_report.summarize(cells, (0.2, 0.2))[-2:], (0, 0))

    def test_incomplete_or_unbalanced_blocks_fail(self):
        header = "cell cpu passes units_per_pass proof block slot side cpu_ns wall_ns pair\n"
        rows = [f"s/c/q 2 4 17 9abc 0 {i} {side} 100 120 0\n"
                for i, side in enumerate([0, 1, 1, 0])]
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "native.tsv"
            full = header + "".join(rows)
            path.write_text(full.replace(" ", "\t"))
            self.assertEqual(native_report.read(path)["s/c/q"], [(0, 0)])
            for invalid in [full[:-len(rows[-1])], full.replace("2 4 17", "2 3 17", 1),
                            full.replace("9abc", "abc", 1)]:
                path.write_text(invalid.replace(" ", "\t"))
                with self.assertRaises(ValueError):
                    native_report.read(path)

    def test_control_checks_cpu_work_contract_and_block_plan(self):
        header = "cell cpu passes units_per_pass proof block slot side cpu_ns wall_ns pair\n"
        rows = [
            f"s/c/batch_find@batch,batch:4 2 4 17 9abc 0 {i} {side} 100 120 0\n"
            for i, side in enumerate([0, 1, 1, 0])
        ]
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "samples.tsv"
            control = (header + "".join(rows)).replace(" ", "\t")
            path.write_text(control)
            plan = {}
            native_report.read(path, plan=plan)
            path.write_text(control.replace("batch,batch", "rows,batch"))
            native_report.read(path, plan=plan)
            for changed in [
                control.replace(":4", ":8"),
                control.replace("9abc", "beef"),
                control.replace("batch_find", "batch_is_match"),
                control.replace("\t2\t4", "\t3\t4"),
                control.replace("9abc\t0", "9abc\t1"),
            ]:
                path.write_text(changed)
                with self.assertRaises(ValueError):
                    native_report.read(path, plan=plan)
