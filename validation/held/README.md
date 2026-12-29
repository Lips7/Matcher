# Held proof archive checker

This kit checks archived held-panel timing TSVs without needing the corpus text. It contains the 200 registered selectors, expected unit counts and proof fingerprints, plus the original generator/reference sources and their checksums. It does **not** contain the external `.docs` or `.rules` files, or any private data.

## Verify archived runs

Run the strict full-stage check from this directory. The checker verifies the staged source manifest, every completed held TSV's 40 exact cells, units and expected proof, all paired block records, and the same CPU/schedule/proof signatures against that panel's AA control. It then requires all five source panels for every role expected by the stage:

```sh
python3 check.py --runs-root /workspace/scratch/ongoing/tenth/pilot/runs
python3 check.py --runs-root /workspace/scratch/ongoing/tenth/ends/runs
python3 check.py --runs-root /workspace/scratch/ongoing/tenth/avx/runs
python3 check.py --runs-root /workspace/scratch/ongoing/tenth/cumulative/runs
```

The stage is inferred from the parent of `runs`. Its required roles are pilot `aa`, `head10`, `live10`; ends `aa`, `ends10`; avx `aa`, `avxends10`; and cumulative `aa`, `ends10`. Pilot and ends require 3 pairs × 4 blocks; avx and cumulative require 2 pairs × 4 blocks. Cumulative uses the ax-isolated AA worker; its five held plans match `tenth/held/plans` exactly. Each role must contain all five `held-{git,gtk,vim,pyo,jni}-{role}.tsv` files with matching `.done` markers. A full role therefore covers 200 registered cells. Partial runs are intentionally rejected by default.

To audit only finished files while panels are still collecting, add `--allow-partial`. It validates every TSV with a `.done` marker and prints missing panel/role coverage; TSVs without `.done` are reported and ignored. A candidate with no matching AA control is reported as unpaired. For example:

```sh
python3 check.py --runs-root /workspace/scratch/ongoing/tenth/ends/runs --allow-partial
```

The archive's separate `/workspace/scratch/ongoing/tenth/validate-held` waits for all pilot AA/head10/live10 and ends AA/ends10 panel markers, then invokes the original `tenth/held/verify.py`. It does not include AVX or cumulative. This kit provides one full-stage CLI for each root.

Check the kit files before use:

```sh
sha256sum -c package.sha256
```

The original holdout source manifest can be checked from its own directory:

```sh
cd source && sha256sum -c manifest.sha256
```

## Recreate expected proofs from local inputs

Source metadata in `source/sources.tsv` records paths and known SHA-256 values for the five public source inputs and the normalization map. No network fetch is performed. If those exact files are already available locally, reproduce generated manifests and all 200 expected proofs with:

```sh
python3 recreate.py --repo /workspace/Matcher \
  --cache /workspace/scratch/cargo/registry/cache/index.crates.io-1949cf8c6b5b557f \
  --debroot /
```

Override these paths for another local cache or repository. The source generator rejects checksum mismatches. It writes the temporary corpus only under a temporary directory, recomputes the independent reference and expected tables, compares them byte-for-byte to the archive, and removes the temporary directory on exit.

To prepare fresh files for a replay, call `prepare.py` with an empty output path. It leaves a generated data directory at `<out>/data` after checking every generated hash and the proof tables. For example, `replay.py` can do:

```python
held_kit = Path("/workspace/scratch/ongoing/tenth/package/validation/held")
run([sys.executable, held_kit / "prepare.py", "--repo", repo,
     "--cache", cache, "--debroot", "/", "--out", out / "held"], check=True)
env["MATCHER_BENCH_DATA"] = str(out / "held" / "data")
```

Use `recreate.py` for a temporary reproducibility check; use `prepare.py` when the replay needs the generated dataset afterward.

## What is preserved

`source/` is a data-free copy of the original `tenth/held` code, proof tables and manifests. Its original `manifest.sha256` covers those files. `source/generated.sha256` preserves checksums for the omitted generated corpus payloads and plans; it does not include the payload text itself. `source/smoke.tsv` records the two original worker smoke cases and worker hashes. The separate `check.py` is self-contained apart from Python's standard library.
