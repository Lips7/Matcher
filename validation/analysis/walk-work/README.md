# Proof8 vs offset8 Callgrind slice

The `run` script is a single sequential Callgrind runner over three fixed cells, with 10- and 30-pass runs for each binary. It refuses to run until `ongoing/main/offset8.log` contains `Finished` and both supplied profile workers exist. `compare.py` derives per-pass event counts by subtracting 10-pass totals from 30-pass totals and dividing by 20; it checks exact proof fingerprints across both binaries and both repetition counts.

Data roots: unseen Bulgarian short-rank512 (`continuum/main/unseen/data`), guarded Arabic natural-other (`rethink/mine/compounds`), and common mixed English medium (`flow/data`). All three use the fixed APIs in `cells`.
