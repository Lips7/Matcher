# Inline two fact owners per spelling

**Screen the two-slot row on ordinary singles before considering integration.** This candidate changes storage for expression evidence only. It affects the common single-owner row as well as shared rows. A gain on the dedicated shared panel alone would be weak support. Across the actual retained dictionaries, the estimated 64-bit posting payload rises 2.32% even though 24,605 boxed slices disappear.

## Why this experiment

The existing compiler already inlines a single owner. It allocates a boxed slice for every row with two or more distinct owners. The independent spelling census in count.py runs a lexical automaton over the projected text. The ordinary short and medium panels contain 258 case-width combinations from 129 dictionaries. They yield 367,308 lexical reports, including 42,188 suffix or alias reports after a head. The model counts projected spellings before checks on raw text, guards, counts, plan choice, early exit and retirement. It cannot determine how many callbacks actually execute.

| Panel | Reports | Pair visits | Pairs among shared | Pairs among all |
|---|---:|---:|---:|---:|
| Ordinary short | 77,561 | 22,147 | 92.52% | 28.55% |
| Ordinary medium | 289,747 | 83,638 | 91.50% | 28.87% |
| Ordinary together | 367,308 | 105,785 | 91.71% | 28.80% |
| Natural | 92,286 | 40,039 | 95.64% | 43.39% |
| Case variety | 206,382 | 46,131 | 100% | 22.35% |
| Western mixed | 15,252 | 3,172 | 39.27% | 20.80% |
| Dedicated shared | 2,400 | 2,309 | 100% | 96.21% |
| Scale | 42,972 | 75 | 100% | 0.17% |

Of the 105,785 ordinary pair reports, 104,479 span raw and transformed scopes. Even with a shared dictionary key they require separate checks. A further 251,965 reports have exactly one owner. Only 5,848 reports belong to a wholly single-owner dictionary. Specializing whole dictionaries to single-owner dispatch would miss most of those visits.

## Implementation and retained invariants

The standalone adjacent9-all.patch against 2b1cf62ee4887d554f52d8b60afb22036500beba includes production changes and a focused unit test. The two parts are also available as adjacent9.patch and adjacent9-tests.patch. No changes to DFA heads, automaton traversal, suffixes, position recovery, rule IDs or query loops are required. The parser keeps its existing alternative container.

The compiler constructs each row after duplicate conditions have been merged. One or two owners sit in an array. A larger row keeps the existing boxed slice. A singleton marks the second fact with usize::MAX, already the unassigned marker in facts::Layout. A valid fact indexes the fanout vector, so it cannot equal this marker. All fields are initialized. The slice length excludes the unused slot. There is no unsafe code, pointer tagging, new allocation on a hit or restriction on the number of public rules. The first-hit shortcut requires a one-element slice with threshold one and an unconditional guard. The new test checks that it stays disabled for a pair and a larger row whose first owner alone would qualify.

The array retains fact order, threshold, scope, guard, sign and direct-hit metadata. Raw alias rows stay separate when their projected keys collide. Equal positive and veto conditions continue to use the compiler's existing ownership rules. The two inline slots cost more for singletons. Every inline lookup inspects the second fact to determine the slice length.

## Static checks

The isolated layout.rs comparison includes a direct three-way One, Pair and Many option. On rustc 1.101.0, optimized x86-64 and AArch64 code takes two conditional branches for that option. The prototype uses one overflow branch and a conditional length calculation. x86-64 emits setne and AArch64 emits cinc for the length. The isolated x86-64 sizes and prototype instructions also agree on rustc 1.91.0, the minimum supported version. The old AArch64 accessor uses conditional selects. Standalone functions can compile differently once inlined into a loop.

| Target | Evidence | Old row | Three-way row | Prototype row |
|---|---:|---:|---:|---:|
| x86-64 GNU and AArch64 musl | 16 | 24 | 32 | 32 |
| Wasm32 | 12 | 12 | 24 | 24 |

For R retained row slots and P pairs, modeled payload changes by 8R − 32P bytes on these 64-bit layouts and by 12R − 24P on Wasm32. The break-even pair shares are 25% and 50%. The old pair lookup loads a box pointer and slice length before reading its owners. The new pair lookup reads the second fact in the row and can address either owner directly. The synthetic one-table ordinary model predicts −9.85% on 64-bit and +15.97% on Wasm32. Real plans can keep separate raw, transformed and combined dictionaries. The compiler census below accounts for this difference.

## Retained dictionary census

The validation-only census.patch inspects compiled matchers on x86-64. It enumerates original, combined and reduced dictionaries, counts each shared Arc once per matcher, and records real target vector capacities and row lengths. cases.py takes the first occurrence of each byte-identical rule file and expression mode within a source panel. It includes 129 ordinary and 50 additional rule lists. Each matcher is counted once, regardless of document count. These are payload estimates. The comparison uses the same owner counts and vector capacities for both representations, including on Wasm32. It excludes allocator rounding, build temporaries, all other matcher state and resident memory.

| Fixtures | Rule lists | Retained tables | Rows | Boxed rows before → after | 64-bit bytes before → after | 64-bit change | Wasm32 change |
|---|---:|---:|---:|---:|---:|---:|---:|
| Ordinary | 129 | 217 | 108,338 | 25,119 → 514 | 3,413,520 → 3,492,864 | +2.32% | +37.15% |
| Ordinary joint | 85 | 85 | 36,038 | 14,894 → 230 | 1,346,528 → 1,165,584 | −13.44% | +10.15% |
| Ordinary combined | 44 | 132 | 72,300 | 10,225 → 284 | 2,066,992 → 2,327,280 | +12.59% | +56.34% |
| Natural | 48 | 78 | 67,039 | 20,220 → 61 | 2,256,952 → 2,148,176 | −4.82% | +24.85% |
| Case variety | 33 | 79 | 23,499 | 1,645 → 0 | 616,616 → 751,968 | +21.95% | +75.44% |
| Dedicated shared | 9 | 9 | 1,842 | 1,830 → 0 | 102,768 → 58,944 | −42.64% | −33.04% |
| Scale | 32 | 96 | 7,958 | 2 → 0 | 191,056 → 254,656 | +33.29% | +99.90% |

Joint matchers retain one table. Combined matchers also retain the two independent dictionaries, which contain many singleton rows. This explains why the compiler census reverses the one-table storage prediction. The average allocator overhead saved per removed pair box would have to exceed 3.22 bytes on 64-bit for total allocated posting bytes to fall. Measuring the allocator is necessary before claiming a realized memory change.

A possible follow-up is to keep a flat evidence vector for whole component dictionaries with only one owner per row. compact-bound.py reconstructs each component's widths by scope and checks totals against the compiler census for every ordinary matcher. It finds 74 such component tables with 28,630 rows, including 68 in combined matchers. The model with flat storage for these tables and the prototype elsewhere gives 3,034,784 bytes on 64-bit (−11.10%) and 2,276,088 bytes on Wasm32 (+19.16%). This omits any table descriptor cost and adds a dispatch choice. Most affected rows are in secondary tables. Defer that experiment until direct query evidence supports inline pairs.

## Validation and decision

The focused test passed, followed by all 94 compiler unit tests in the default-feature debug build and the separate ignored census test. Formatting, diff checks and clean patch application passed. The isolated cross-target assembly check covers type sizes and accessor code only. This work contains no performance timings. Use ordinary single-query measurements by family and contract, with separate controls on almost entirely single-owner tables (scale and logic), highly shared rows, guarded cases and varied fanout. Compare active and inactive routes and a separately linked binary before attributing changes to the extra load or the avoided indirection. Check batches and allocator overhead independently. See guard-review.md for the separate boundary-class opportunity.

## Reproduction

Use a checkout at the baseline and a directory containing these files. Set OUT to that directory and SCRATCH to the regenerated external fixture root. Run the layout inspector where the three Rust targets are installed. Existing count.txt and layouts.txt also support the metadata calculations without rerunning the external scans.

```sh
cd "$OUT"
python3 count.py --repo "$REPO" --scratch "$SCRATCH" > count.txt
sh inspect.sh x86_64-unknown-linux-gnu aarch64-unknown-linux-musl wasm32-unknown-unknown > layouts.txt
python3 posting-model.py > posting-model.tsv
python3 cases.py --scratch "$SCRATCH" > cases.tsv
cd "$REPO"
git apply "$OUT/adjacent9-all.patch" "$OUT/census.patch"
cargo test --locked -p matcher_rs --lib posting_width_counts_fact_owners_and_preserves_scopes
cargo test --locked -p matcher_rs --lib compiler:: -- --test-threads=1
POSTING_CASES="$OUT/cases.tsv" POSTING_OUT="$OUT/census.tsv" cargo test --locked -p matcher_rs --lib census_compiled_postings -- --ignored
python3 "$OUT/census-summary.py" > "$OUT/census-summary.tsv"
python3 "$OUT/compact-bound.py" --repo "$REPO" --scratch "$SCRATCH" > "$OUT/compact-bound.tsv"
```

Keep census.patch out of production. It is an ignored validation test that compiles rule lists without running a scanner. The layout measurements describe one compiler revision. Rust does not promise those enum sizes or that exact assembly.
