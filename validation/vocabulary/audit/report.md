# Frozen vocabulary supplement audit

## Proof and layout

- All 27 cases and 216 selector IDs passed the cross-product check: three language panels, three fixed lengths, three dictionary sizes, and all eight single/batch contracts.
- Every case has its exact rule/document pair. All 12 documents byte-match the pinned eleventh window for that language and length. The plans are headerless 72-cell files; the shared external index is headerless and has no `external/` prefix.
- Training split hashes reproduce the frozen 35% paragraph partitions. Every selected raw and normalized term has training-paragraph document frequency one; normalized terms are stable under the pinned map. Rule counts, scopes, guards, operators and SHA-256 values match the dictionary audit.
- Recomputed proof, rule digest and result digest match the independent `tenth/package/validation/held/source/reference.py` `check_case` for all 27 cases. Each proof is registered for all eight API cells with 12 units per pass.

## Match profile after freezing

- Across the 27 cases, 34/324 document-case pairs are nonempty (10.5%); 60/71712 rule/document slots are positive (0.1%).
- Rates by prose length and rule count (same underlying oracle across the eight output contracts):

|Length|Rules|Nonempty document rate|Oracle rule-hit density|
|---|---:|---:|---:|
|long|24|0.055556|0.003472|
|long|128|0.138889|0.002170|
|long|512|0.583333|0.002170|
|medium|24|0.000000|0.000000|
|medium|128|0.027778|0.000217|
|medium|512|0.138889|0.000326|
|short|24|0.000000|0.000000|
|short|128|0.000000|0.000000|
|short|512|0.000000|0.000000|

- The eight APIs have different return shapes, but this reference computes one common rule/document proof. The hit densities are oracle-level results, not API-specific output counts or performance measures.

## Caveats

- Rare terms are chosen by training-split document frequency, which prevents using query-window answers to tune the selection. However, windows and training paragraphs come from the same work, so topic leakage remains.
- Terms with training df=1 may be misspellings, names or archaic vocabulary; this panel is intentionally a rare-term stress supplement and does not represent ordinary user vocabulary.
- Documents remain excerpts of one public-domain literary work per language. They do not cover conversational text, contemporary prose, or other genres.
- Positive rates can differ by language/size because terms naturally recur unevenly. No post-generation hit-rate filter or selector replacement was applied.
- The input rights notes are the embedded Project Gutenberg notices and provider representation; this audit does not make an independent legal finding or rights claim outside the United States.

The report and audit tables contain metadata and aggregate statistics only; they include no raw book or generated rule text.
