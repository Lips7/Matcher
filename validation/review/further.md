# Follow-up architecture review through bb6183af

This source review uses existing expression fixtures, prior raw timing files and Python models. I did not compile or benchmark the Rust code. The accompanying files contain aggregates only.

## Additional prototype to run

Try the existing buffered evidence scanner on medium text when each of the six lanes has space for at least two maximum pattern lengths. In search/lanes.rs, Index::blocks, keep every currently admitted group. Inside the group-only branch, reject a view below MIN_EVIDENCE_BYTES only if text.len() < 128 or *max_len > text.len() / (2 * LANES). Leave MIN_EVIDENCE_BYTES itself alone. It also selects the alias plan and sizes the early ID window. The existing !early gate in Index::evidence avoids delaying immediate witnesses. This change is independent of the literal-only channels trial.

The idea comes from the spill policy in Table::ordered. Lane zero delivers matches as it runs. The other three lanes queue columns with a match in any of those lanes. A ninth such column discards that queue, reconstructs a state before the current end in lane zero, then runs serially through the remaining suffix. In a normalized view with N bytes and longest pattern W, stride S = floor((N − W + 1)/4), width F = N − 3S. A one-based accepting end E after F contributes column (E − F − 1) mod S. Several accepting ends may contribute the same column. A six-lane block of length 128–383 under the proposed width gate fits the 341-state capacity per lane even if every position accepts.

I modeled one normalized dictionary and one complete normalized view for each novel case in de, en, es, fr, it, nl, pt, ro and sv. These are the nine languages in this panel with short words and ASCII-initial keys at each of the three rule sizes. Median queued columns on English medium views below the block threshold are 28.5, 41 and 45.5 at 24, 128 and 512 rules respectively. The simulation counts accepting ends before checking guards, source spelling or final rule acceptance, as required by this queue. It assumes a single unfiltered dense DFA beginning at zero. Other compiler choices, start skips, early answers or transformed views may reduce the actual exposure. Instrument a diagnostic build to check selected scans if timing contradicts the model.

| Size | Dictionary × document pairs | Eligible four-lane lengths under 384 | More than eight later columns | Proposed additional buffers | Previous CPU for three complete-result APIs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Short | 3429 | 1830 | 740 | 0 | 6.84 ms |
| Medium | 2025 | 1311 | 1311 | 1311 | 31.94 ms |
| Long | 543 | 0 | 0 | 0 | 61.86 ms |

CPU is the sum of medians per cell of side zero cpu_ns / passes / units_per_pass, multiplied by documents, for find, find_all_into and match_ids_into in the previous guard pilot. The calculation charges each input once per API. It includes all documents in each size band. These times describe the prior panel's size and do not predict a speedup. Measure the medium cases separately from the witnesses and the unexposed long controls. Include shorter sparse English words, unrelated scripts, the 128/384 transitions, first and last matching ends, overlapping suffixes and counted alternatives crossing lane seams. Guard against a regression from 16 KiB stack probes on sparse inputs. If that regression is material, a conditional switch to buffered evidence after actual overflow would be more selective but would require proving replay ownership. Reject the simple change if it fails the controls.

## Why widening the prefix filters is a poor first test

In English case24, 14 of 36 distinct normalized keys occupy two bytes and 11 occupy three. The medium document set contains 3,946 starts with an exact two-byte word, three-byte word or four-byte prefix out of 28,153 starts with four bytes available. That gives a 14.0% lower bound on candidate density for this family of filters. Case128 gives 5,794 / 28,153 or 20.6%. In a VBMI simulation reserving one wildcard bucket per short width, candidate density reaches 17.5% and 27.93% respectively. With the existing cumulative verification budget, approximately 79.36% and 90.83% of bytes remain for ordinary scans after switching back. The model ignores the last two possible short starts and excludes guard/verification cost. The case128 remap also needs independent-order validation before it could ever use this filter. The effect is present in other Western dictionaries. A rare two-byte spelling in an otherwise sparse dictionary would be a different experiment.

## Coverage and sampling

short_terms.py parses generated expression syntax and puts both raw keys and transformed keys through the shipped normalization map. Its output uses the short_terms.txt and probe_terms.txt filenames. The probe simulation reports one folded dictionary as a surrogate and cannot decide actual dispatch for raw-only dictionaries. The fresh, confirm and hold panels each have nine medium expression dictionaries whose union contains an ASCII start and no short key. The ordinary panel has 24 and alternate has 27. Novel has zero such dictionaries with at most 512 distinct keys. Nineteen have ASCII starts and a short key within that cap. Counting the ordinary panels alone overstates coverage for users with frequent short terms.

For a static approximation of the remapped scalar opportunity I required an unstable raw spelling and non-ASCII initials on every normalized key. I then tested all source characters for an alias retry, including every mapped supplementary scalar. Compared with the odd-rules-only alphabet estimate, the retry totals for these panels stay unchanged.

| Family | Distinct dictionaries | Short retries | Medium retries | Long retries |
| --- | ---: | ---: | ---: | ---: |
| Natural | 11 | 0 / 1102 | 0 / 825 | 5 / 264 |
| Language | 6 | 30 / 674 | 108 / 480 | 28 / 124 |
| Novel | 2 | 0 / 136 | 0 / 150 | 2 / 48 |

These are dictionary × input counts before the actual parser, cost, DFA, size, witness and ASCII rejection gates. They should not be reported as dispatch coverage or pooled as independent observations. A stronger census would log the chosen plan for each dictionary, invocation goal and view length, followed by counts of attempted probes, actual dense switches with remaining bytes, alias attempts, escape position and fallback reason. Run this once outside timed measurements. Report separately by query API, dictionary and length bucket, including the unchanged and unsupported groups. For unsampled dictionaries, stratify by the minimum spelling length, fraction of short terms, normalized instability, initials, first-hit distance, observed accepting ends per byte and output density. Reuse panel weightings only for the measured strata. A whole-workload claim would require caller weights or an explicit sensitivity analysis.

## Review of bb6183af

No correctness or memory-safety blocker found in the final patch. The raw spelling rows remain aligned after sorting, including duplicate normalized keys. Width-preserving aliases draw their labels from an unmodified table. Unknown nonempty expansions reset the walk, possible contributing misalignment escapes, and an unmapped supplementary character can safely reset because a supplementary dictionary label prevents constructing this trie. A nonempty replacement map is checked before this remapped group can be built. This proves that the nearest transformed neighbors used in normalized_class suffice. The final revision clears ID and range scratch on retry. The projected path also resets position and count epochs. Only an already-complete non-veto witness can exit before an escape.

The new differential test compares separate raw and normalized dictionaries with the shared build, checks the single query family and batch positions, and covers asymmetric guard expansions and threshold-adjacent padding. An additional narrow check would make a mapped supplementary scalar the actual source of a contributing key. The shipped NORMALIZE map sends U+1D6C2 to Greek lowercase alpha. Add a raw guarded 𝛂 and a normalized α{2} alongside the existing test dictionary. Input α 𝛂 should satisfy the normalized exact count with a span of 0..7 bytes and the raw guarded spelling at 3..7. Input α 𝛂 α must fail that exact count. This distinguishes ignoring all supplementary symbols from correctly replaying the relevant one. The existing 𝐀 and 𐐀 examples do not produce any label in that test dictionary.

## Reproduction

From this directory run python3 -B short_terms.py, python3 -B short_terms.py probes and python3 -B replay.py. Compare output to short_terms.txt, probe_terms.txt and replay.txt respectively. These scripts read the existing local fixtures and timing files without modifying them. They reconstruct only the generated expression grammar used by these fixtures.
