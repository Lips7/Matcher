# Partial vector trials

The p5.patch file applies directly to 5036736. The ordinary and extended profile executables link the same engine. The extended harness adds only the archived external dictionary loader. All timing runs use CPU 4, one Cargo build job, and the bench profile on the AMD x86-64 host. Other vCPUs were active. The controls use profile-fencedext against itself. Each measured pair verifies the complete fixture proof and unit count. Read the native_report summaries for paired CPU and elapsed changes. The summary.py helper groups the rounded CPU medians in the console logs for exploration.

## Results against 5036736

| Trial | Cases | Cells | CPU | Elapsed | Lower | Higher |
| --- | --- | --- | --- | --- | --- | --- |
| p1 padded block | UD pilot | 27 | +3.43% | +3.40% | 0 | 6 |
| p2 masked loads in array::from_fn | UD pilot | 27 | +9.04% | +9.83% | 0 | 12 |
| p3 explicit masked loads | UD pilot | 27 | −10.24% | −10.27% | 18 | 0 |
| p3 | DE, ES, EN | 63 | −10.56% | −10.59% | 49 | 0 |
| p3 | FR, IT, NL | 63 | −11.89% | −11.99% | 54 | 1 |
| p3 | stress | 216 | +1.70% | +1.69% | 34 | 57 |
| p4 first anchor and no triple tail on longer patterns | DE, ES, EN | 63 | −11.02% | −11.10% | 45 | 0 |
| p4 | FR, IT, NL | 63 | −11.26% | −11.20% | 50 | 1 |
| p4 | stress | 216 | −2.97% | −2.88% | 29 | 9 |
| p5 first anchor for short VBMI windows | DE, ES, EN | 63 | −8.99% | −9.02% | 41 | 0 |
| p5 | FR, IT, NL | 63 | −10.17% | −10.25% | 49 | 0 |
| p5 | stress | 216 | −3.93% | −4.08% | 29 | 9 |

All UD cases here are short frequent, midrank and infrequent literal sets from the two existing panels. The pilot uses three APIs on the first panel. Full UD screens use seven APIs. The stress screen includes three APIs on 72 artificial inputs with 8, 32 or 128 patterns. They vary between immediate, late, near and absent hits plus repetitive and mixed-script rows across four length bands. An eight-term control can select a non-vector scanner. These inputs were used during development. They do not represent traffic weights. The 128-pattern 48–69 byte early-hit stress case still cost 17.90% extra CPU on is_match in this screen.

## Why these variants differ

A full four-byte filter on VBMI needs at least 67 input bytes. The release engine never vectorizes shorter rows. A stack copy into a padded block adds overhead. The first masked trial also became slower. In p2-vbmi.S an outlined array::try_from_fn helper materializes each load through another call with stack copies. In p3-vbmi.S the four masked loads appear directly inside the vector loop entry. Only the first n lanes are enabled, where n counts complete starts. The same mask clears output lanes. The final three-byte start is still the scalar verifier's responsibility. The guarded_last_page diagnostic in guards.rs uses a protected second page and all input lengths from zero through 136. It tests every detected x86 backend with all candidate bits set. The checked-in test compares the visitor order and flags to the one-byte scalar oracle. The full library suite passed at p5.

P3 selected vector probes at 16 bytes for both small and windowed dictionaries. It lost on immediate short witnesses. P4 keeps a scalar scan below 35 bytes or when the initial four-byte window survives the anchor table. It also skips terminal three-byte checks on dictionaries lacking triples. P5 retains the original non-VBMI dispatch, avoids additional per-index metadata and leaves the small-literal cutoff intact. Only the existing VBMI backend can cover a single partial vector. The first-position test chooses a scanner on 32–63 byte windowed inputs. Both scanners begin at offset zero.

The replay.py helper models the selected four-byte windows on the two UD panels. It excludes the German frequent dictionary because its builder rejects the extra verification work. Of 34,316 possible starts on 746 eligible partial rows, 734 positions survive the vector masks. These counts precede exact verification, early exits and fallback budgets. See replay.txt.

## Local reproduction

Use a clean detached worktree at 5036736. D denotes this directory. The b script saves a source patch and temporarily applies the external benchmark patch. It calls the local batchlab/build helper. The m script uses the existing profile-fencedext reference. Output paths must be new. Generate plan files with plan.py and stress inputs with hazard.py. The pilot uses two pairs, four blocks and 4 ms. The remaining screens use two pairs, four blocks and 3 ms.

    taskset -c 4 bash
    . /workspace/scratch/tool-env
    . /workspace/scratch/business-results/env
    export CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/workspace/scratch/scan-target
    git apply "$D/p5.patch"
    bash "$D/b" p5 ext
    bash "$D/q" p5 ud1 ud2 hazard
    bash "$D/guards" p5
    cargo test --locked -p matcher_rs --lib

The paths in the collection helpers refer to the original workspace. Archive scripts and inputs are in archive/matcher-validation. External corpora need the original generation step.
