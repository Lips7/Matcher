# Joint9 Callgrind slice

Ran once with `nice -n 10 ./run`. It measured proof8 against joint9, sequentially on one CPU, with Callgrind cache and branch simulation enabled. Each cell has 10- and 30-pass samples per binary; `compare.py` subtracts those totals and divides by 20 for per-pass event counts. The run completed without rebuilding either profile binary.

## Exact cells and data sources

| Plan | Cell | `MATCHER_BENCH_DATA` |
|---|---|---|
| `natural-other` | `external/ar-medium-tail128/find_all_into` | `/workspace/scratch/rethink/mine/compounds` |
| `natural-other` | `external/ru-short-head512/is_match` | `/workspace/scratch/rethink/mine/compounds` |
| `natural-cjk` | `external/ja-medium-head128/match_ids_into` | `/workspace/scratch/rethink/mine/compounds` |
| `natural-cjk` | `external/ko-medium-head2048/find_all_into` | `/workspace/scratch/rethink/mine/compounds` |
| `novel-hold-s` | `external/fr-long-case512/find_all_into` | `/workspace/scratch/continuum/unstable/novel` |

All five cells were confirmed in the corresponding files under `/workspace/scratch/ongoing/ninth/plans/` before the run. The two data roots contained 289 and 199 files respectively; deterministic path-plus-content SHA-256 digests at run completion were `c50a6a60b09a3387a552e22b768b8aea3381bcf65713e36630e8672fcdce554e` and `4d282be05bd0b62e5675c1b1bf3232c6f354941616c534dd9bdc193238bec380`.

## Worker provenance

- `profile-on-proof8`: source tree `/workspace/scratch/ongoing/main/proof8`, revision `9b9fdadfb4ffe0fc2af8cc83fe38361fd10827b2`, executable SHA-256 `121162484b9d8d9217f37b2445cb5e6dcf2a10895bfba11bcc8e41c5894f746d`.
- `profile-on-joint9`: source tree `/workspace/scratch/ongoing/main/joint9`, revision `2fa419e0d8fd19ae1526e278315d85de14828ef0`, executable SHA-256 `95dc8f0eeae782683d930300029e7ad62281b94f983f3611a9e3611e0d86518c`.

## Result and limits

`totals.txt` reports per-pass event counts and deltas. `proofs_equal=5 all_cells_reps=10,30` confirms each cell's fingerprint matched between proof8 and joint9 and between the 10/30-pass runs:

| Cell | Units / fingerprint | Ir proof8 | Ir joint9 | Delta |
|---|---|---:|---:|---:|
| Arabic medium tail, `find_all_into` | 75 / `eec0839136ead2d2` | 907,994.05 | 758,164.35 | −149,829.70 (−16.5%) |
| Russian short head, `is_match` | 127 / `2b4ed3877dbfba9b` | 383,452.25 | 367,786.70 | −15,665.55 (−4.1%) |
| Japanese medium head, `match_ids_into` | 75 / `b133af19ee8e6504` | 847,180.65 | 848,264.30 | +1,083.65 (+0.1%) |
| Korean medium head, `find_all_into` | 75 / `a5920a57a8d607ed` | 1,286,447.90 | 1,234,243.95 | −52,203.95 (−4.1%) |
| French long case, `find_all_into` | 12 / `f21dbf2aa1409b1d` | 3,849,028.40 | 3,558,250.20 | −290,778.20 (−7.6%) |

These are instruction and simulated cache/branch event counts, not wall-clock performance measurements. Per-pass values are deltas between separate 10- and 30-pass runs, so tiny or fractional deltas can reflect measurement noise. This is a five-cell spot check and does not replace the wider ninth panels.
