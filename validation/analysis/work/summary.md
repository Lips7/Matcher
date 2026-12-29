# Eighth Callgrind checks

All five cells completed using the supplied profile workers. Each side has 10- and 30-pass Callgrind data; `compare.py` computes `(30-pass totals − 10-pass totals) / 20` and rejects any proof mismatch across builds or repetition counts. No builds were run.

## Selected counter deltas

Values below are candidate minus baseline per pass; they are Callgrind event counts, not wall-time estimates.

| Cell | Ir delta | Bc delta | Bcm delta | Proof |
| --- | ---: | ---: | ---: | --- |
| `external/ru-medium-case128/find_all_into` | -159054.25 | -33319.00 | -968.25 | `75 29a04fac2f28480e` |
| `external/ar-medium-tail128/find_all_into` | -20308.35 | -4510.90 | -98.50 | `75 eec0839136ead2d2` |
| `external/uk-medium-rank0n192/find_all_into` | -331142.45 | -69066.60 | -1610.95 | `80 36e2bd52475ead91` |
| `external/en-medium-terms24/find_all_into` | -44049.75 | -0.60 | -39.45 | `75 d0a12f3f3011a2c8` |
| `external/en-medium-terms128/find_all_into` | -1.30 | -0.20 | -211.00 | `75 d4218d902ad328e1` |

The raw 10/30 outputs, Callgrind data and logs are adjacent to this file. `totals.txt` contains all 13 events and the per-run verified proof records. The two AVX2 cases completed under Callgrind on this host.
