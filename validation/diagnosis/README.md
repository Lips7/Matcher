# Continuation-byte filter and paragraph diagnosis

Apply payload.patch to c85ef090e29e47cbdfe22179c0081df82af07f73. This patch includes focused tests and is independent of the handoff trial. The external measurement harness uses extended.patch. The results here describe a shared AMD EPYC 9V74 VM on CPU 1 with AVX-512 VBMI. Physical performance on other processors remains unmeasured.

## Design and invariants

The existing six-byte prefix table is useful even for rare terms. In the controlled CJK paragraph experiment, dropping it costs 21.27% CPU, including 32.60% on Japanese tail512. The current two-mask prefilter is selective at small sizes. Disabling it costs 16.29% CPU on Japanese tail128. Applying it indiscriminately to larger sets also raises costs. The improvement keeps the prefix table for exact verification.

Two adjacent three-byte UTF-8 characters carry four continuation bytes. Their six payload bits are more selective than the common lead nibbles. The new filter reuses the twelve ordered byte-pair tables on bytes 1, 2, 4 and 5. It leaves all six payload bits intact. Every genuine six-byte prefix has one common bucket bit in all twelve rows, including collisions. A candidate enters the existing tag lookup and complete word check. The verifier also checks the two leading bytes. The builder first proves that all spellings contain the required six bytes. The new filter requires a six-byte scan rather than a nine-byte scan, the existing prefix index's minimum of 128 words, a 64-row SIMD backend and at most 512 words. Narrow backends keep the original lookup. The ordinary additional pair prefilter is redundant for this path and is omitted.

Each vector block covers unique starts. A last partial vector suppresses starts already visited. A dense run returns the first unchecked byte to the ordinary prefix scanner, which tests UTF-8 leads and accepts arbitrary byte offsets. There is no need to slice a str at that offset. U+1861 produces the sequence E1 A1 A1, all congruent modulo 64. A repeated run makes every lane a candidate and triggers fallback on a continuation byte. The focused test checks the exact handoff, overlapping hits, alias rejection, candidate ordering and every short alignment. A second test exercises all supported x86 backends including SSSE3 and both AVX2 layouts independently of the cost gate.

Literal find and is_match often settle in the first few bytes. A preliminary full-probe version slowed several common literal first queries by 40–77% even though it improved exhaustive queries. The submitted patch preserves the original immediate lookup for literal first/witness requests. The plain challenge's final first-query CPU changes were +0.56% for find and −1.27% for is_match, without a flagged slowdown for either. The exhaustive changes were −37.07% for find_all_into and −33.39% for match_ids_into.

## Paired evidence

Use python3 -B report.py from this directory to reproduce results/direct.txt from the included TSVs. The clean samples compare c85ef090 with c85ef090 plus payload.patch. Their matched A/A controls compare c85ef090 with itself. Each cell used two fresh worker pairs, four alternating ABBA/BAAB blocks per pair and 3 ms calibration. A paired call verifies both workload and result proofs. The report takes median log ratios within each worker pair, medians across pairs and equal-weight means across APIs and fixtures. CPU and wall ratios are geometric. Unit and replay columns weight by baseline cost per document or complete pass. Low and high flags require every fresh pair on both clocks to exceed the 90th percentile absolute A/A drift in the same direction. This is a screening criterion. Panels overlap, and these figures are not production traffic estimates.

| Panel | API cells | CPU | Wall | Unit CPU | Lower | Higher |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Short expressions | 44 | −2.73% | −2.64% | −1.71% | 13 | 3 |
| Medium expressions | 44 | −17.52% | −17.66% | −12.54% | 22 | 0 |
| Long expressions | 44 | −31.21% | −32.17% | −24.76% | 37 | 0 |
| Expression batches | 132 | −19.58% | −19.76% | −23.57% | 79 | 0 |
| Plain literals | 72 | −19.68% | −20.03% | −36.06% | 27 | 1 |

The expression measurements cover the 11 eligible Chinese, Japanese and Korean 128/512-rule sets in the earlier natural compound panel. Batch uses the same inputs. The independent literal panel has common and infrequent 256-term dictionaries at all three document sizes. Three expression slowdowns involved short frequent-word vocabularies, Japanese head512 find and find_all_into and Korean head512 find_all_into. The plain slower cell was Japanese short head256 match_ids_into. The raw timing files and worker hashes are included. The packet contains no corpus text or binaries.

Native x86 and emulated AArch64 NEON each passed 14 focused tests with the submitted patch. The logs are in results/clean-test-native.log and results/clean-test-arm.log. These are correctness checks. Reproducing source runs requires the local fixtures referenced by the scripts and labels, including the external harness, and detached source directories. The standalone report only needs Python and this packet.
