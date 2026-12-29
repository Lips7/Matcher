# Delay single-document setup until the first accepting DFA state

I would test a single-document consumer of the existing short-row scanner. The work it can remove is independent of which rule wins. The same scan can emit IDs, every source range, or one deterministic range. The design leaves `is_match` and `find_any` alone because they can already finish on a prefix, use local masks or avoid projection. A separate test would be needed before routing any witness through this consumer.

## Prototype

`third/scalar.patch` is an additive delta on `df9e0c06` plus `next/polish-all.patch` (base patch SHA-256 prefix `4eda83265735`). Its private worktree is `third/scalar-try`. The entire base patch is staged only there. The unstaged delta is the prototype. There are no commits or product checkout changes from this work.

* Compile a three-way `RowPlan` at construction. One source-aligned expression dictionary must cover all rules. Select either the existing combined index or the single group. Preserve the direct-majority path, local anchors, Quads, filtered or non-DFA indexes, nonfolding transforms and folded groups with a saturation table. For IDs, keep local masks as well as ordinary evaluation of guarded or counted shared routes. The batch code previously evaluated these same predicates on every call.
* For input shorter than 64 bytes, check for mandatory non-ASCII terms and for non-ASCII normalization keys before using a folded DFA. A whole-document ASCII case change preserves byte offsets and boundary classes. An edit such as ß → ss or fullwidth Ｃ → c routes to normal projection before any DFA evidence is consumed. The 64-byte cutoff is the first length at which the current ordered DFA can split (`search/lanes.rs::can_split`). Above it keep existing scans, including the new long-input shortcut.
* `BatchDfa::single` calls the existing `Dfa::probe` and keeps the first accepting state plus its end. No accepting state means no scratch acquisition, counters, query finalizer or output. With a state, use the existing per-row proof consumer. Using one state avoids a second query scan and a separate hit buffer. A complete negative decision is possible immediately only if the complete dictionary lacks a match. A hit whose guard or raw spelling fails still runs the remainder of the row.
* `RowEvidence::visit` walks every output in the saved state, including inherited suffixes. It resumes from that same state on the first unconsumed byte. The pending text is present either after the single probe or after a full batch event buffer. A complete batch row has no pending text. There is no restart at the root, no previously consumed end to suppress, and no limit on suffix-chain length. The existing consumer still checks source spelling, projected guards, counts and vetoes. A repeated pattern can saturate only through the pre-existing raw shared consumer.
* This shares the source-aligned consumer across batch and single queries. The ordinary projected and multi-view paths retain their existing code. Check whether the compiler emits extra copies of the collector for different output closures, an important performance risk outside this path.

## Prior work checked

| Archive | Why it matters |
|---|---|
| `archive/architecture-validation`, `validation/experiments/README.md` | Local proof storage and optional windows were tried. The shorter shared bitmap loop hurt eight matrix rows. More queueing or pooling yielded inconsistent gains. |
| `archive/matcher-validation`, `validation/README.md` | Isolating the 16 KiB block frame helped short queries. Keep any new short entry free of a batch-sized stack allocation. |
| `archive/matcher-horizon`, `validation/dispatch/README.md` | A hot dispatch change was sensitive to inlining and unrelated code layout. Recheck bypasses and stack frames on the final worker. |
| `archive/matcher-rethink`, `validation/audit/README.md` | Only 1.9% of short events qualified for spelling retirement in that study. A new per-hit retirement test would have limited upside on those rows. |
| `archive/matcher-continuum`, `validation/plan/README.md` | Direct raw dispatch already removed common view setup. Short CPU fell 12.15% for the selected raw family and a separate sparse-slot generation experiment was flat at +0.12%. A new slot layout is a weaker proposal. |
| `archive/matcher-axiom`, `validation/review/challenge.md` | Scratch hoisting across batches was raised, along with the need to avoid nested TLS borrows. A single scalar probe can instead delay the first borrow until there is evidence. |
| `archive/matcher-ongoing-01`, `validation/batch/README.md` | Four-row interleaving reduced short mixed and raw batch CPU by 25.42% and 29.86%. The ordinary batch control moved +0.88%. These figures include lane parallelism that a scalar query does not get. A direct-majority regression reached 259.71% in an earlier trial. |
| `archive/matcher-ongoing-02`, `validation/shared/README.md` | The broad common-consumer pilots cost 7–11% on ordinary short mixed and raw batches. Preserve the selective shared-route gates and keep the new scalar caller separate from ordinary multi-view dispatch. |

I found no archived trial of handing the first individual accepting state directly to `RowEvidence` on a single query. Batch continuation in `59ba90e4` and the scalar terminal report in `13c17aee` are distinct precedents. The latter changes a Unicode trie report. The former batches up to 24 accepting ends before resuming the DFA.

## Safety checks and replay

`scalar-check.log` passed. `scalar-batch.log` records 24 passing targeted tests. The added DFA test compares full sequences of pattern IDs and byte ranges against overlapping Aho-Corasick reports across leading offsets. The prefix abcd is still inside abcdef when bcd, cd and d fire at its fourth byte. Those three reports and later terminal and suffix reports must each appear once. Other cases include UTF-8 suffixes, dense overlapping fff, no matches and a first terminal at the final byte. The added query differential checks 1,440 combinations including raw-only, normalized-only, stable and remapped scopes against `Compiled::all_positions` outside the new public dispatch. It includes count upper bounds, alternate suffixes, raw case, vetoes and boundaries around 63/64/65 bytes. Holding the scratch borrow over an evidence-free query verifies the deferred acquisition.

To replay in a fresh private worktree, apply `next/polish-all.patch` and then `third/scalar.patch`. Run the following.

```sh
cargo check --locked -p matcher_rs
cargo test --locked -p matcher_rs --lib 'batch::tests' -- --test-threads=1
```

The additional local admission test in `scalar-audit.rs` reads generated external panels rooted at MATCHER_SCRATCH. Append it temporarily to `matcher_rs/tests/unit/query/batch.rs`, run `cargo test --locked -p matcher_rs --lib single_row_diagnostic -- --test-threads=1 --nocapture` with the data present, and restore the original test file. This extra diagnostic stays out of the prototype patch. It checks ordinary evaluator results for eligible rows and counts scanner activations without querying clocks. No timing comparisons were run for this review.

## Decision tests

1. Pair the actual production delta against polish with the same harness and fresh A/A. Report admitted and bypassed cells separately. Compare sparse misses, dense hits, short Unicode edits, mixed-case aliases, frequent shared terms and the 64-byte boundary. Include warmed single ID queries, both range APIs, and controls covering unchanged witness and batch paths. Distinguish per-query cost from replay weighting.
2. A short dense row can pay more for dispatching the first state and continuing bytewise than the four-byte contiguous loop. A bypassed folded query can perform the normalization-key check twice. Guarded and counted targets still require full evaluation, so compare projected late edits and repeated uppercase impostors.
3. If most sparse rows use Quads, retain that scanner. The next distinct experiment would defer the evaluator until its first verified posting while preserving the existing SIMD filter. Avoid an upfront DFA prepass over those rows. For hits with many suffixes, measure the cost of the checked DFA continuation. A cursor bound to the correct table could validate the resumed state once instead of repeating the check for each byte.

## Actual compiler admission

The standalone diagnostic in `scalar-audit.log` passed all 4,558 admitted rows against ordinary range collection. A miss in this table means zero accepting DFA ends before guards and spelling checks. These counts supersede an earlier screen based only on the spelling and input bytes. Documents repeat across experiments and dictionaries.

| Input panel | Dictionaries with a row plan / total | Total document rows | Under 64 bytes | Position rows | ID rows | No accepting end | One end | Five or more ends |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Mixed case | 27 / 33 | 4,014 | 1,773 | 1,533 | 1,533 | 26 | 86 | 1,006 |
| Raw control | 29 / 33 | 4,014 | 1,773 | 1,657 | 1,657 | 67 | 133 | 968 |
| Ordinary rules | 0 / 24 | 3,048 | 1,472 | 0 | 0 | 0 | 0 | 0 |
| Fresh, confirm and hold | 0 / 27 | 3,429 | 1,599 | 0 | 0 | 0 | 0 | 0 |
| Repeated and support controls | 50 / 55 | 3,444 | 1,440 | 1,368 | 879 | 434 | 227 | 284 |
| Natural | 0 / 48 | 5,532 | 1,758 | 0 | 0 | 0 | 0 | 0 |

The 1,533 admitted mixed rows have 10,238 accepting ends. Raw has 9,637. Any win there would need to come primarily from the simpler hit path. Only 11 of 5,168 source-aligned rows in the 64–127 byte sensitivity range had no accepting end. Extending the cutoff simply to remove empty evaluator setup has weak support. All 24 ordinary dictionaries have Quads, as do 25 of 27 Western control dictionaries. The other two use anchors. This is the strongest reason to test a separate, single-document Quads path.

The staged base and additive patch were rechecked after restoring the diagnostic. Their SHA-256 prefixes are `4eda83265735` and `d73ace58a524`.
