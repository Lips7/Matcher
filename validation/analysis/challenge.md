# Literal workloads on 4c093421

## What the recurring regressions establish

Use the unseen and unseen-batch panels with family literal, Transform::NONE. Several language-s and language-b expression fixtures share the same printed identifiers. The external runner takes the family from index.tsv, and the cumulative script correctly distinguishes these panels. The old flag list alone is a poor basis for a dictionary heuristic.

- Rank and size are confounded. The generator takes words 1–192 or 513–1,536 from training text. Both reuse the same held-out documents per language and length. There are seven 1,024-word dictionaries, each repeated at three document lengths and across eight API wrappers. A rank or language label must never enter dispatch.
- I re-read the archived TSVs for release, terminal, reports and polish against c85ef090, followed by the newly completed sixth bounded results. The first four use byte-identical A/A controls. Bounded uses new controls and different CPU assignments. Only one cell clears both clocks in every comparison, hy-short-rank512n1024/batch_find. Its paired CPU changes were +24.9%, +12.5%, +8.8%, +10.4%, +10.6%. The polish baseline is about 53 ns per document, so its paired effect is about 5.5 ns. Five of fourteen rank512 polish flags repeated in bounded. The literal scanner source did not change between these last two builds. Layout, repeated-corpus locality, predictors, noise and API setup are confounded.
- A source-level reconstruction from the sorted literals puts all seven rank512 dictionaries on scalar dense rows. Each passes the disjoint-character and BMP gates and misses the three-byte PrefixIndex. Estimated scalar row storage ranges from 291 to 903 KiB, all under the 2 MiB cap. The five two-byte-initial dictionaries also fit the auxiliary byte DFA budget. The two three-byte-initial ones cannot use that route. The 256-byte crossover in query/literals/plain.rs is a real distinction.
- The table reports CPU geometric changes across the actual archived cells, independent of flag status. The two-byte sets have 120 cells, including 20 short and 40 medium/long exhaustive cells. The other 48 cells are Georgian and Tamil. A short Tamil fixture contains only two documents. These are descriptive repeated measures.

| Comparison | All rank512 | Two-byte | Two-byte short exhaustive | Two-byte medium/long exhaustive | Three-byte |
|---|---:|---:|---:|---:|---:|
| release | −7.0% | −2.33% | −3.76% | −1.74% | −17.64% |
| terminal | −8.5% | −3.90% | −5.69% | +0.07% | −19.01% |
| reports | −6.9% | −2.96% | −1.56% | −0.25% | −16.06% |
| polish | −6.7% | −1.95% | +0.61% | +0.74% | −17.70% |
| bounded | −3.9% | +0.29% | +7.84% | +0.18% | −13.77% |

The weak group deserves investigation, especially short exhaustive scans. There is no evidence of a common regression at the row-budget cutoff. Nor is it safe to dismiss the Armenian case as noise. A static reconstruction on its 97 short documents estimates 33 misses, only three inherited first reports, and a median of 13 scalar steps through first acceptance or exhaustion after the lead skip. Additional first-report shortcuts alone have limited room there.

## Architecture to test

Prioritize eliminating repeated work from exhaustive batches. PlainIndex::Search can already hold a full auxiliary byte DFA. The single-document visitor selects it for text at least 4 × MAX_OVERLAP_PATTERN bytes, preserving the scalar start filter. In contrast, PackedRules::batch_dfa sees only the primary scalar index, so eligible returns None and collect invokes one query per row. Use the existing auxiliary transition table and interleave complete independent rows before splitting within an individual row. This removes repeated scalar batch fallback setup and avoids overlap between intra-row lanes. Retain exact row offsets, all fixed suffix outputs, original IDs, one proof per ID and independent seen state.

With one baseline document per API cell on polish rank512, batch_find and batch_is_match together cost only 1.12% of the CPU sum. Exhaustive batch IDs and positions on the five two-byte sets at medium and long lengths cost 39.29%. This is potential exposure before eligibility checks, not a speed prediction or traffic estimate. A separate follow-up could interleave independent scalar rows with an explicit state and byte cursor per document. Retire on the first acceptance for witnesses, and hand inherited first outputs to the existing earliest refinement. Avoid mixing that change into the exhaustive experiment.

The earlier footprint packet at ongoing/package/validation/footprint/README.md showed large reversals when suppressing the auxiliary index on sparse tail versus frequent head words. Reordering identical documents also changed timing direction. The axiom review found a fixed-width grouped pair walk regressed unseen by 7.68%, and two 16-bit row encodings in the footprint packet failed to buy reliable CPU savings. This argues for preserving the existing index, filters and budgets.

## General challenge profile

Cross vocabulary rank and cardinality independently, with disjoint word draws at 128, 512, 1,024 and 2,048 entries, including near-budget and over-budget dictionaries. Hold out separate languages and distributions. Include two-byte, three-byte, mixed-width, predominantly ASCII input, unrelated scripts, long late hits, dense overlapping suffixes, nonconsecutive IDs and empty rows. Compare sequential, shuffled and grouped duplicate documents. Sweep 255/256/257 and 4095/4096/4097 bytes, batches around 4 and 8 rows, uneven mixed lengths and reused output. Include single-call controls, scalar-only, auxiliary active and filtered/unfiltered route controls.

First collect route counts off clock, including actual accepted start offsets, lane refills, bytes advanced, fallback bytes, early exits, duplicate reports, suffix depth and the fraction in auxiliary rows. Compare each result to an independent per-pattern first substring oracle and per-document public single APIs. Then use a same-binary selector outside the timed loop and separately built baselines, fresh A/A on each core, randomized ABBA/BAAB order, multiple process pairs and longer targets than 3 ms. Report block medians by CPU and wall, paired direction, absolute ns/document, equal-fixture, equal-document and replay costs. Reject a result that disappears on shuffled documents, changes sign between binaries, or shifts meaningful cost onto untreated short or sparse rows. Do not optimize a collection of individual flagged identifiers.

## Reproduction

Use scripts/perf/native_report.py read with shared plan per control/sample pair, drift and direction. Aggregate median log CPU per cell then exponentiate the group mean. Divide baselines[cell][1][0] by baselines[cell][0] before summing one-document shares. The inputs are ongoing/package/validation/main/runs/{unseen,unseen-batch}-release.tsv, ongoing/second/package/validation/cumulative/runs with terminal and reports, the corresponding third cumulative runs with polish, and ongoing/sixth/runs with bounded, each with panel-aa.tsv. Inspect continuum/main/unseen/gen.py and data/external. Count one scalar row per distinct proper scalar prefix including root, with width alphabet size + 1. Auxiliary byte budget uses every distinct byte prefix including full patterns and root, times the next power of two of byte alphabet size + 1, times four. This review ran no matcher binaries or timing.
