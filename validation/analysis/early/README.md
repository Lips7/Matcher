# Prove a witness on the source before projecting it

**Test source12-all.patch against ad72f3d36224362e4205baf90026c1f73cb718cf.** The candidate changes joined is_match and find_any. Existing batch calls delegating to any may inherit it. No Rust builds, benchmarks or large replays ran in this review.

## Where the second pass can go away

query/position.rs currently checks a clean folded prefix for unguarded presence, checks edits across the text for other stable uncounted groups, or constructs projected windows for counted groups. A failed positive witness may visit overlapping windows. Remapped inputs use a joined scan when the first 128-byte window covers the document. Longer remapped inputs without a normalized scalar trie deliberately preserve independent raw and normalized witnesses.

The new path runs the existing folded Group::independent_evidence on the original text immediately. It keeps candidate filtering, thresholds, pending conjunctions and veto handling. A veto-free proof can finish before an edit check or projection, even if unrelated edits occur elsewhere in the input. After an unsuccessful walk, only_ascii_case_changes can still certify the complete source evidence. Otherwise the ordinary evaluator runs with cleared speculative evidence. The candidate uses the existing 512-byte witness probe and 128-byte remapped limit. All-veto groups remain unchanged.

I initially expected the second dictionary scan on remapped paragraphs to be redundant. All 142 sampled case128 and case512 paragraphs in that size range already had a satisfying raw rule. The completed raw scan can even settle a raw veto, since the normalized group cannot contribute to it. The prototype therefore preserves that independent path.

Prior work at 6da1dc69 and bb06a7a4 carried facts across windows and consumed a clean prefix for unguarded presence. Commit 17cd04b8 shared the first witness window. The case8 trial consumed a borrowed view after its preflight. Baseline ad72f3d3 reduces projection cost. This proposal reverses when the text-wide precondition is checked and uses the normalized neighbor classes added in 2b1cf62e. It adds a Boolean to Group and a compile-time stability check, with no new query allocation.

## Proof

1. An eligible folded index changes only ASCII case. The compiler requires nonempty normalization outputs. Stable joint groups must have no changing key. Remapped groups already reject an unstable transformed subscriber at construction. Hence a transformed hit in the source is also a contiguous normalized occurrence. All interior non-ASCII scalars are stable. Distinct occurrences remain distinct because each source scalar contributes bytes. Other edits may add matches.
2. Remapped raw targets still require their original spelling. Stable raw targets reject ASCII capitals in folded hits. Raw guards read the source. Normalized guards use boundary::normalized_class, which examines the outer replacement characters of the immediate neighbors. This handles neighboring expansions without creating a new text view.
3. Ids::notify can terminate only on a positive-only proof. An exact upper count contributes an overflow veto, so additional occurrences cannot invalidate an early result. An interned fact may be both a veto and a positive condition. The prototype uses the original nomination logic and never infers ownership from the first subscriber.
4. Absence and vetoable results require complete evidence. If hidden edits remain, ids.clear resets speculative nominations, proved bits and pending entries. A projected counted scan starts a fresh epoch. Presence-only and uncounted paths ignore speculative counts. The tests cover repeated calls, expansions, guards on both kinds of neighbors, raw case aliases, overlapping counts, late vetoes and the 128 and 512 byte cuts.

## Opportunity and adverse controls

coverage.py takes eight evenly spaced rows per eligible dictionary from the archived mixed-rule panels, independently of timings. It checks every occurrence in this small sample. All modeled positive-only source winners were real winners. On clean source the entire winner sets agreed. Eligibility and proof counts come from static reconstruction. Different dictionaries can share documents. Actual callback order and collisions in the waiting table can postpone an early return.

| Family | Dictionaries with eligible rows | Eligible rows | Source proof | Clean post-check | Replay | Proof despite edits |
|---|---:|---:|---:|---:|---:|---:|
| Ordinary short | 63 / 129 | 504 | 178 | 309 | 17 | 7 |
| Ordinary medium | 45 / 129 | 354 | 240 | 104 | 10 | 26 |
| Case variety short | 27 / 33 | 216 | 159 | 55 | 2 | 7 |
| Case variety medium | 9 / 33 | 71 | 71 | 0 | 0 | 6 |
| Western short across three panels | 18 / 18 | 144 | 12 | 126 | 6 | 0 |
| Western medium across three panels | 18 / 18 | 142 | 82 | 56 | 4 | 8 |
| Ordinary rules short | 18 / 24 | 144 | 7 | 128 | 9 | 0 |
| Ordinary rules medium | 18 / 24 | 141 | 87 | 48 | 6 | 12 |
| Git, GTK and Vim mixed rows | 12 / 12 | 96 | 12 | 76 | 8 | 0 |

Ordinary includes case, western and rules subsets, plus 54 natural and additional-language controls per width without an eligible folded plan. Six exception dictionaries per width are all-veto. The software sample excludes raw-only groups and the longer JNI and PyO3 sections. The 69 ordinary folded dictionaries per width supplied 552 sampled rows before applying the veto and length limits. All rows are modeled under the existing compile and dispatch choices.

Short eligible documents total 32,755 bytes, with 1,013 on fallback rows. Medium has 127,251 bytes with 3,304 on fallback rows. The ideal earliest qualifying end accounts for 24,488 and 73,032 visited bytes respectively, assuming an entire walk on rows without a positive proof. Existing paths can already stop early. These sizes cannot be interpreted as time savings.

shares.py reads the previously saved views11 side of probe and exposure, using median per-document CPU across visits and one query per single API cell. Groups with a sampled eligible row carry 50.90% of ordinary short is_match CPU and 24.53% on medium. Relative to all four single APIs the affected cells carry 9.86% and 2.40%. Weighting each cell by its observed source-only proof fraction gives 23.73% and 16.08% of is_match CPU potentially exposed to an early positive proof. These are workload shares. The ASCII preflight can be cheap, and failed dirty rows add a scanner walk. Sparse western and software groups are important adverse controls alongside dirty misses, non-ASCII expansions and late vetoes.

## Why find stays unchanged

A later discovery can reveal an earlier transformed occurrence. Even clean text can contain an earlier unfinished conjunction, repetition or vetoable owner. The existing first-match frontier resolves a few owners via additional exact searches and starts at 1,024 bytes. Earlier trials had costly adverse cases with missing counterparts and late vetoes. See ../../next/frontier-review.md and ../../next/fused-review.md.

I tested a different sufficient condition on admitted rows. Compute the earliest positive lower bound over all guard-valid terms, including incomplete counts. If the first owner needs just that one occurrence and has no veto, the earliest clean-view result is settled. Only 22 of 504 short and 6 of 354 medium rows met that condition. All 28 were case-variety rows. The total full match counts were 281 and 309. No sampled western or software row met it. Even those 28 require ordering evidence that a buffered end scan or a Quads scan handing off to an end scanner cannot supply at its first callback. A separate speculative first-result path is unjustified on this evidence.

## Offline replay

source12.patch and source12-tests.patch are separate for review. source12-all.patch contains both. base is a source snapshot of the baseline and trial includes only changed files. The model imports ../../eleventh/structure/structure.py and its prior tables. The drafts directory contains intermediate diagnostics excluded from replay.

```sh
(cd base && git apply --whitespace=error --check ../source12-all.patch)
(cd trial && git apply --reverse --check ../source12-all.patch)
python3 -B coverage.py | diff -u coverage.txt -
python3 -B shares.py | diff -u shares.txt -
sha256sum --check SHA256SUMS
```

