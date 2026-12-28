# Reusing the first normalization key

## Review of e74570a through 5cb2380

I recommend reusekey with the pipeline and compiler assertions in 5cb2380. Keep the stream exclusion in the first-match probe. The largest defensible benefits come from reusing the proved prefix for projection and settling frequent first hits early. Gains on unrelated routes also vary with the binary.

The generated NON_ASCII_NORMALIZE_KEY bit covers input keys, including expansions with only ASCII output. The compiler requires pure NORMALIZE, full ASCII lowercasing and no uppercase ASCII output for the folded automaton. For exact DELETE companions the original rule transform disqualifies this automaton. The widened compiler assertion documents that constraint. The sparse walk still returns the first matching lead in source order across word and vector boundaries. The suffix shares its end with the original text, so subtracting lengths gives a UTF-8 boundary. No contextual mapping enters this scalar-local stage.

The prefix copied to the projection preserves its byte count. append_edits records it when the first width change or multi-scalar expansion needs a span. A borrowed hit still verifies raw case, and an owned hit compares original bytes. The shared projection, cache-sized tiling, source guards and progressive witness cut retain their own proofs. Test the first key on either side of a word, vector and window cut, a same-byte-width expansion, a changing edit following upper- and lowercase ASCII, no key, and repeated use of scratch.

| Paired change against horizon-delivery | Cells | CPU | Repeated lower | Repeated higher |
|---|---:|---:|---:|---:|
| Reusekey, original six languages | 270 | −4.0% | 56 | 0 |
| Reusekey, Portuguese, Romanian and Swedish | 135 | −8.9% | 31 | 0 |
| Reusekey, Danish, Czech, Indonesian and Turkish | 120 | −7.8% | 49 | 0 |
| Same four languages, long find_all_into | 12 | −28.2% | 12 | 0 |
| Order, built-in controls | 70 | +2.9% | 0 | 8 |
| Exclude, built-in controls | 70 | −1.0% | 0 | 0 |
| Exclude, original frequency bands | 90 | −6.2% | 22 | 0 |
| Exclude, Portuguese, Romanian and Swedish | 18 | −14.0% | 6 | 0 |
| Exclude, four additional languages | 48 | −11.2% | 25 | 0 |

The first two reusekey panels combine mixed and literal rules. The four-language set uses normalized literals at three frequencies. In the three-language set, 58 of 71 long texts contain a non-ASCII key. A total of 75,769 of 295,887 bytes precede the first such key on these changed texts. The corresponding four-language figures are 44 of 60 and 62,437 of 250,726. Denominators include all documents once. I used the project NORMALIZE map and the raw text before any edits.

The unconditional order change slowed English long built-in find and batch_find by 27–30%. For NORMALIZE, stream_dfa with Goal::First has already consumed non-ASCII stream plans. The only stream plan that reaches the extra ASCII check proved ASCII. Exclude removes a redundant pass. The prefix check remains limited to 4–16 KiB with the upper boundary excluded. The first 64 bytes conservatively settle 64 of 71 long documents in Portuguese, Romanian and Swedish for the frequent dictionaries. Prefix savings alone cannot explain movement on unrelated paths. All four-language medium texts were under 836 bytes, and a conservative early hit was available on only one non-ASCII long infrequent Czech, Danish or Turkish document. Order's hold A/A wall drift was 56.8%, exclude's 12.3%.

I read the native paired schedules and controls in runs/*-reusekey, hold-order, arch-core, arch-order and unseen. I used medians of alternating block log ratios within a process pair, then medians across pairs. CPU changes are equal-cell geometric means. Both clocks in both process pairs must clear the matched control's 90th percentile absolute log drift for a repeated direction. These descriptive screens reuse fixtures and related APIs.

## Literal first and ID extension on 5cb2380

**Promote key-ids.patch subject to final engine QA.** The existing first-position fallback still classified the entire text and could walk it again to normalize. The ID fallback similarly called search_pipeline before applying the transformation. When the first ordinary edit lowercases ASCII, only_ascii_edits can scan again for a non-ASCII key. Reuse the first such key. Keep existing streaming, shift and settled prefix scans ahead. For first positions use Projected::folded, for IDs retain only the text, copying and ASCII-lowercasing the proved prefix and appending edits over the suffix. Borrow the original text when there is no key. Keep nonfolded plans on their existing path. There is no added length or vocabulary threshold.

The literal ID call owns LITERAL_BITS separately from the projection borrow. The first query runs before its competing query. No nested scratch borrow was apparent. Every transformed word in an eligible plan contains an ASCII letter. This also excludes the competing optimization restricted to wholly non-ASCII barrier words. A future cleanup could share the short text append loop with the existing edit emitter while preserving the no-span ID route.

| Horizon-key-ids against horizon-offset | Cells | CPU | Wall | Repeated lower | Repeated higher |
|---|---:|---:|---:|---:|---:|
| find | 87 | −9.73% | −9.58% | 33 | 1 |
| match_ids_into | 87 | −5.32% | −5.27% | 28 | 1 |
| batch_find | 66 | −12.90% | −12.96% | 31 | 0 |
| batch_match_ids | 66 | −7.73% | −7.58% | 26 | 0 |
| Built-in normalized and folded controls | 140 | +0.92% | +0.98% | 2 | 2 |

For the 26 infrequent single cases per API, find saved 8.25% CPU and match_ids_into saved 7.05%. The midrank equivalents saved 10.31% and 5.99%. Gains were largest in mixed UTF-8 dictionaries. Across 25 long cases apiece these saved 22.59% in find and 13.27% in IDs. Medium saved 9.03% and 4.34%. Short changed +0.04% and +1.80%. The 21 ASCII-only dictionaries, which can stream, changed −0.66% and −1.76%. This is a vocabulary classification. It cannot tell which documents streamed. The tested training dictionaries have at least 127 distinct terms, exceeding the shift-plan limit. Smaller built-in cases serve as controls.

A longer repeat confirmed Dutch long normalized find +8.74% and batch_find +10.16%, matrix/normalize-short-hit/match_ids_into +6.22% and corpus-holdout/zh-short-normalize/match_ids_into +3.25%. The latter's initial +23.73% magnitude did not persist. The French short ID increase did not repeat. I see no basis to add another dispatch cutoff or to claim a gain for all inputs. I found no further material broad change supported by these experiments.

### Reproduction

I used the same extended profile harness for both binaries. The production source of horizon-offset differs from 5cb2380 only in debug assertions. The Cargo records for both engines and profiles show fresh=false, optimization level 3 and debug assertions off. I ran the benchmark proof checks. No separate test or lint build was run for this scratch prototype.

Use clean scratch destinations and the documented tool environment. Run key-ids-build with CPU 3 affinity and niceness 4, then key-ids-plan.py after prepare.py and the hold and unseen data generators. The regular panel uses six languages at three term frequency bands and three lengths. Extra uses four additional languages at three frequencies and two lengths. Late uses the three previously flagged languages at the frequent band and three lengths. Batches omit short documents. Inputs remain in the original fixture directories and should be omitted from archives.

Run key-ids-bench on CPU 3 with the default settings of 3 ms, two pairs and four blocks, then run it with MS=6 BLOCKS=6 PAIRS=3 and arguments key-ids spot-regular spot-builtin. Each panel uses a matching unchanged-worker control. key-ids-labels records the configurations. Recompute with python3 -B key-ids-report.py and python3 -B key-ids-report.py key-ids spot-regular spot-builtin. I changed the shell wrapper to parameterize the longer repeats during the first run, causing an end-of-file diagnostic after all fourteen initial worker runs finished. The revised wrapper passed bash -n and ran the repeats. The report validated all 18 TSVs with exact plans, schedules, CPU, units and proofs, totaling 30,128 samples.
