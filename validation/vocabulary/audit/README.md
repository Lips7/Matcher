# Proof dataset audit

Re-run the stdlib audit with:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 /workspace/scratch/ongoing/twelfth/vocabulary/audit.py
```

The script verifies input hashes, the fixed 35% split hashes, selector cross-products, exact reused document windows, rare-term membership, normalized stability, dictionary metadata, per-case proofs against the tenth held reference, and all plan/expected registrations. It writes only aggregate digests and rates here; no raw book text or rule strings are emitted.

- `report.md`: concise results and limitations.
- `case-proof-rates.tsv`: per-case document and oracle rule-hit rates with reference digests.
- `length-size-rates.tsv`: aggregate by prose size and dictionary size.
