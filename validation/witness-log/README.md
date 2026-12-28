# Batch witness validation at 0b44ee5

Recommend `7.patch`. The detached worktree has that diff only. The new boundary test and the six existing scanner tests passed. The same result was checked across both witness APIs. No ordered query changes.

Four lanes first advance up to 256 bytes between document refills. A surviving row can finish independently if the warm-up for eight windows fits both the scanned prefix and one eighth of the row. The maximum eligible pattern width is 32 bytes. The remaining slice including the probe must hold at least max(512, 64 × maximum width) bytes. Search the final 64 bytes before four overlapping windows covering the middle. Each boundary replays at most maximum width minus one. Return the actual matching state and offset. The partially occupied drain retains its six-window policy.

| Patch | Experiment | Outcome on English 128 dev and holdout |
|---|---|---|
| 1 | Six-way scan after 64 hit-free bytes | −70% and +44% |
| 2 | Four-way after 256 bytes | −19% and −18% |
| 3 | Six lanes over successive 1536-byte blocks after 128 bytes | −8% and −27% |
| 4 | Probe the last 64 bytes before the middle on long rows | −50% and −11% |
| 5 | Share this policy with the partial drain | −33% and +28%, dev 1024 also +40% |
| 6 | Active rows only, overlap budget tied to length | −49% and −18%, four random hits at width 64 cost 25% more |
| 7 | Also bound overlap by actual interleaved progress | −49% and −18% |

## Measurement

Numbers are changes in CPU per document against the same batch API. Negative favors the patch. English corpus sets have only eight documents. Speed depends on exact hit positions and duplicate occurrences. Each numbered patch applies independently. `N.tsv` holds raw paired measurements on CPU 1. `N.log` has medians per cell. Binaries use the shared bench helper and one Cargo build job under `/workspace/scratch/batchlab`. Patches 1–5 use `profile-flowwN` and 6–7 use `profile-flowwNext` against `profile-checked`. Panels 1–4 use two pairs, four blocks and 3 ms targets on Boolean queries. Panels 5–7 use three pairs, four blocks and 4 ms targets across both APIs.

Additional comparisons use the identical `outside/external.patch` harness on both sides, baseline `profile-floww0ext`, two fresh pairs, four blocks and 4 ms targets. `make_random.py` generates 128 random patterns and 128 independent texts per case, widths 8/32/64/65/128, lengths 768 or 8192 ±100. Each text gets zero, one or four uniformly sampled non-overlapping matches. `validate_counts.py` independently checked all 3840 documents, recorded in `inserts.tsv`. The separate `wideinputs` panel uses the existing 24 wide cases. Every worker validates its answers and reports the workload proof.

## Final checks

Use `clean7*.report` and `clean-summary.log`. The first external control overlapped compilation, so `clean` reran both sides and A/A sequentially. The reports use `native_report.py` process-pair medians. Across 60 random cells CPU cost fell 5.83% and wall cost fell 5.86%. Both clocks cleared A/A drift on every pair for 25 favorable cells and zero unfavorable cells. For 8 KiB texts and widths 8/32 the four-cell means from individual CPU log medians were −16.8% for misses, −17.7% for one uniform hit and −4.4% for four. Existing wide cases cost 2.79% more CPU and 2.95% more wall time, with 11 of 48 consistently slower and at most +5.5% CPU by cell median. This small regression remains.

The corpus 4096 cases improved 3.6% on dev and 6.7% on holdout. Varied literals changed +1.2% and +0.4%. ASCII dense, long early and long miss sets improved 18.6%, 17.9% and 21.3% over the two APIs and batch sizes. End-heavy cases benefited much more, so the synthetic batch average does not predict a typical gain.
