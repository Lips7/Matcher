# PrefixIndex and the normalization pass

**Prefer measuring triples7 alongside keys7 and links7.** The mixed-expression panel already filters most eligible starts. The normalization pass can still decode nearly all characters in some scripts. Moving first-literal SIMD later is a separate experiment on other inputs.

## Where the index actually runs

For natural-cjk, 15 of 18 dictionaries pass the joint stable-expression and six-byte prefix tests across three lengths. Every accepted word starts with two three-byte scalars and lengths are 6–27 bytes. The surviving independent groups have no shared threshold across alternatives and no ASCII starts for Quads. The other three dictionaries (ko head2048, tail2048, tail512) contain unstable raw spellings and use different plans. The earlier diagnostic's 18 medium index labels and 15 PrefixIndex lexical hit counts match the model. For the four scalar dictionaries its counts of checked starts, nonzero tags and comparisons also match exactly.

On this VBMI machine, 11 of the 15 use Continuations through InStartOrder::visit, including mixed-expression witnesses. The other four have 2,048 terms. In the archived real panel none of 159 dictionaries pass the index size and width criteria or qualify by an alphabet split. CJK dictionaries there contain at most 96 rules. Effects on real timing from a change confined to PrefixIndex indicate secondary influences, such as code layout. Raw, untransformed literal dictionaries also skip the expression normalization barrier.

The completed natural-cjk A/A TSV under seventh/runs contains 216 single cells. Summing each cell's median process CPU nanoseconds per document, VBMI-eligible fixtures carry 40.73% of cost across 132 cells. The four scalar families carry 32.45% across 48 cells. The remainder contributes 26.82%. These are costs of complete queries within the panel, including output and first-query shortcuts. They do not measure time spent in PrefixIndex or project production traffic.

## Candidate costs and alternatives

A full lexical scan of each eligible natural dictionary and document once gives the counts below. Vetoes, guards, counted thresholds, first-result cutoffs and visitor saturation can change actual work. The model checks ordered collision lists against the complete word bytes.

| Natural families | Scalar lead probes | Actual tag probes modeled | Nonzero tags | Extra long hashes | Comparisons | Equal six-byte keys | Full matches | Exactly six-byte matches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 128/512, VBMI | 351,531 | 25,675 | 22,542 | 5,147 | 22,471 | 21,012 | 20,822 | 18,655 |
| 2,048, scalar | 121,590 | 121,590 | 19,256 | 4,704 | 18,174 | 14,156 | 13,885 | 12,503 |

- The hash candidate streams after SIMD are already selective. An additional starting-pair filter cannot remove much. Among scalar probes, only 5,442 of 121,590 starts lack a three-byte second lead. The largest opportunity for keys7 is direct acceptance of six-byte words. It can also reject 1,459 and 4,018 mismatching six-byte comparisons without fetching longer spelling offsets. It adds 12 bytes per stored entry, including the ASCII base in a split index. For split dictionaries the extra storage could be reduced by using local rather than global entry ordinals.
- A simpler single six-byte chain with no long routing would check 25,467 and 23,126 entries, up from 22,471 and 18,174. On the independent UD scalar family the increase is 10,614 to 16,284. Short-key clustering also threatens the current maximum chain of 64. Keep the long verifier when clustering makes a short slot expensive. A second full-size table or indirect remap for rare exceptions is difficult to justify.
- links7 reduces lookup depth at the cost of direct table traffic. At 2,048 terms the original table has 64 KiB of tags and 128 KiB of heads. A 32-slot-per-term u32 table uses 256 KiB and brings the larger width into the negative path. A 16-slot u32 variant would need separate tag bits for both halves of each bucket to retain negative selectivity. This would reduce the maximum link range to 28 bits unless using local ordinals. A split with many ASCII words is the stress case.

## First-literal SIMD

The current restrictions are meaningful. archive/matcher-ongoing-01:validation/diagnosis/README.md reports +40–77% on several common literal first queries when enabling whole-input SIMD immediately. The accepted exhaustive-only change reduced CPU for plain find_all_into by 37.07% and match_ids_into by 33.39%. The 11 mixed families improved by 2.73%, 17.52% and 31.21% across short, medium and long queries. Earlier prefix admission in archive/matcher-continuum:validation/fold/results/natural-cjk-prefix.txt improved 216 single cells by 6.81%, with 17 tail128 regressions among 18 flagged increases. Dropping PrefixIndex altogether cost 21.27% on the earlier controlled paragraph panel. The PEXT and variable-width multiply trials in archive/matcher-axiom:validation/probes/README.md studied other dictionaries and showed strong sensitivity to frequency and construction costs.

If first-literal latency deserves another experiment, keep the first two existing 8/9-byte scalar groups. For an unanswered query with at least 69 bytes remaining and an existing Continuations filter, run that filter from the next unchecked byte. Offset all callbacks and preserve its exact restart point even inside a scalar. Verify starts against the whole tail, allowing the first word to cross the group boundary. The model includes all three eager tags in a dense scalar group and the last overlapping vector. For vocab's six eligible 256-term families the modeled first tag count falls from 39,297 to 11,109 with 1,762 vector blocks. Of 1,310 calls, 588 enter SIMD and 329 early hits return before the cut. Independent UD data give 13,441 to 5,913 with 607 vector blocks on 361 of 760 calls. The remaining risk is the 82 vocab and 74 UD hits in the first 16 bytes after that cut. These tag counts omit the cost of twelve SIMD pair checks per vector and backend dispatch. A first trial should include short, common dictionaries and the negative controls. This change alone would leave natural-cjk's joined visitor unchanged.

## Portable normalization trial

The stable mixed group can leave text unprojected if all words are stable and non-ASCII, no transformed guard observes the changed neighbor and every non-ASCII normalization output is absent from the input's edits. The existing NON_ASCII_FOLD barrier proves the last condition by checking source keys. The other non-ASCII metadata bit, NON_ASCII_NORMALIZE_KEY, also includes expansions into ASCII. The fifth-round leaders and utfkey trials changed that second test. They had limited aggregate effect, e.g. −0.13% and −0.59% across 492 short cells. The earlier horizon/results/map/tail.patch already tried a 65-byte threshold and overlapped vector tail. A second full classifier is less attractive than accelerating the remaining exact walk.

The coarse SIMD filter tests the leading byte and a class of the second continuation. More than eight candidates per 64-byte block send the remaining source to the scalar path. For the natural Japanese long set, all 21,820 characters remain even though no source key produces a relevant change. An offline agglomerative regrouping from 1,064 to 945 possible lead/successor pairs still leaves the Japanese CJK path unchanged. Even an exact first-two-byte test leaves 20,675 of 22,227 characters after VBMI in the combined long CJK set. An exact triple addresses this remaining work directly.

**Prototype** in seventh/triples7-all.patch, based on 9b9fdadf. No compiler admission, dictionary storage, SIMD or public contract changes. At the old dense-word handoff the specialization activates only when the word contains at least one 1110xxxx byte. The rounded source start excludes continuations of previously checked keys. In valid UTF-8, leads at offsets 0, 3 and 6 of a nine-byte slice identify three complete scalars. Combining the low 4+6+6 bits reconstructs each BMP code point, even at unaligned addresses. A zero intersection with the OR of all three existing scalar masks advances by exactly nine bytes. Otherwise the ordinary one-character check runs from the same source position. It preserves the earliest changed suffix, even with several active stages. Interrupted runs can resume. A short final tail uses the same scalar loop.

| Once per distinct document set, NON_ASCII_FOLD | Scalar chars after existing SIMD and word checks | Grouped characters | Triple checks attempted |
| --- | ---: | ---: | ---: |
| Natural CJK short | 9,630 | 7,083 | 4,379 |
| Natural CJK medium | 11,167 | 9,513 | 4,511 |
| Natural CJK long | 22,208 | 19,680 | 9,002 |
| Natural Hindi | 57,039 | 30,600 | 36,028 |
| Natural Arabic and Hebrew | 12,603 | 0 | 0 |
| UD Japanese | 37,132 | 33,228 | 14,769 |
| UD Tamil | 28,583 | 21,387 | 14,166 |

Treat each UD row as source-language sensitivity only because those particular rules are plain literals. Counting each natural eligible dictionary with its own documents gives 211,473 grouped characters of 244,926 in CJK and 395,073 of 662,778 across all 99 fixture sets passing the simple stable barrier screen. These sums assume a single full barrier check. Witness windows, short-circuiting and other plans alter actual counts. In particular, a successful triple still reads **three** scalar masks. Savings can come from independent decoding, fewer branch decisions and less iteration, with no automatic reduction in table loads. Runs of one or two such scalars separated by spaces, changing text near byte zero and supplementary-heavy strings are important controls. Third-byte bitmap lookup could remove part of the arithmetic, at a storage cost.

## Reproduction

Run `python3 -B prefix-count.py` and `python3 -B prefix-fold.py` in this directory with the shared scratch and archive roots available. The first script reads the natural A/A TSV, archived medium plan/counter file, original .rules and .docs, and the shipped normalization map. The second simulates the existing map prefix checks and the portable handoff with two distinct metadata masks. It counts each distinct document file once per panel and marks nominal repetitions separately. A screen for a stable barrier is only a potential route outside the traced dictionaries. The panels reuse texts, so their results are not additive. The source patch and test were formatted and diff-checked only. No new timing or build was performed for this review.
