# Held proof archive checker

This kit checks archived held-panel timing TSVs without needing the corpus text. It contains the 200 registered selectors, expected unit counts and proof fingerprints, plus the original generator/reference sources and their checksums. It does **not** contain the external `.docs` or `.rules` files, or any private data.

## Verify archived runs

From this directory run `python3 check.py --runs-root ../probe/runs`. Substitute `wider`, `thresholds`, `positions`, `scanner` or `choice` for `probe` to check each of the other held panels. Each comparison covers all five sources and 200 selectors per worker. Every selector has two process pairs and four blocks per pair. The checker verifies sources, schedules, digest and unit counts against independent answers and each cohort's control.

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
held_kit = Path("/workspace/scratch/ongoing/eleventh/package/validation/held")
run([sys.executable, held_kit / "prepare.py", "--repo", repo,
     "--cache", cache, "--debroot", "/", "--out", out / "held"], check=True)
env["MATCHER_BENCH_DATA"] = str(out / "held" / "data")
```

Use `recreate.py` for a temporary reproducibility check; use `prepare.py` when the replay needs the generated dataset afterward.

## What is preserved

`source/` is a data-free copy of the original `tenth/held` code, proof tables and manifests. Its original `manifest.sha256` covers those files. `source/generated.sha256` preserves checksums for the omitted generated corpus payloads and plans; it does not include the payload text itself. `source/smoke.tsv` records the two original worker smoke cases and worker hashes. The separate `check.py` is self-contained apart from Python's standard library.
