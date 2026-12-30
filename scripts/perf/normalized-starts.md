# Skipping impossible starts in normalized literal queries

Base ec881f60. The [previous long-input comparison](long-normalization.md)
found that two-word dictionaries could lose a selective byte filter when
literal witnesses switched to scalar labels. Of 208 document and dictionary
combinations, 162 had no match. Neither the number of words nor the number
of matching UTF-8 lead bytes is an adequate planning signal. For example,
the two words in pair 06 share a byte that occurs 5699 times in the two
article partitions. Their first characters occur ten times. In pair 12
the initial characters occur 420 times without a single complete word.

## Proof

Use the existing three-byte SIMD filter. An occurrence in the normalized
text starts either on a source initial or inside the expansion of an
input scalar. Include every source key whose replacement contains an
initial anywhere, even after the first character. An unsupported short
key or a table with too many distinct leads retains the original scanner.
All table hits have high nibble E or F at the start, hence even collisions
begin on a scalar boundary in valid UTF-8.

A projection sentinel leaves the rest to the existing scanner. Otherwise,
a root label must accept the initial. If that root child has no output,
another participating scalar must immediately follow. A projection on
that next scalar counts as participating. A disjoint replacement cannot
join two runs because normalization has no empty outputs. Stop at the
first possible start, and add the skipped bytes back to both ends of a
leftmost result. A materialization retry still has the entire input.
For dense candidates, share the same verification budget with the
continuation and four-byte probes. Resume at the first unchecked start.

## Procedure

Use [paired workers](separators.md), both orders on one pinned CPU, three
pairs of four blocks targeting 5 ms each, equal document frequency per
cell. The baseline for the enlarged dictionary panel needs the updated
matcher_rs/benches/suite/evidence.rs in both builds. A pair is one
disjoint two-word slice of the original command vocabulary.

```bash
pairs=(evidence{,-holdout}/zh-sparse-normalized-direct-pair-{00..12}/{is_match,find})
sizes=(evidence-holdout/{zh-long,zh-sparse,zh-short,en-long}-normalized-direct{,-4,-8,-16,-64,-256}/{is_match,find})
controls=(evidence-holdout/{zh-long,zh-sparse,zh-short,en-long,bank-short}-normalized-{direct,links}/{match_ids_into,find_all_into,batch_match_ids,batch_find_all})
```

First include original initials and edits contributing **any** word
character. Resume at the first table candidate. Over the 52 pair cells,
is_match CPU / elapsed dropped 50.1/50.1% and find dropped 59.3/59.5%.
Check the initial and its successor next, then restrict the generated
preimages to initials. This avoids falling back for unrelated changes.

The final paired check used 2 ms blocks for the high-ratio pairs.
Both orders agreed on results. CPU / elapsed per document fell
89.7/93.5% for is_match and 89.4/93.8% for find. For pair 06 both
CPU costs fell 91.1%. On holdout, Callgrind instructions per is_match
averaged 75153 at baseline, 43680 with a candidate-only probe, 8846
with neighbor verification, 8850 with only initial preimages and 8952
with the shared density limit. Use five passes minus one as in
[positions](positions.md). The clocks overlap builds on other CPUs.

With 4 and 8 words respectively on zh-long, CPU fell 70.9% and 56.6%
for is_match and 67.7% and 57.6% for find. On zh-sparse the reductions
were 90.6% and 87.5%, 90.6% and 86.7%. Both 26-word dictionaries need
ten distinct lead buckets and retain the scalar route. The 40 control
cells had pooled CPU changes of -1.9% for match_ids_into, -0.3% for
find_all_into, -0.9% for batch_match_ids and -1.1% for batch_find_all.

The expanded size panel also exposed a cost on short input. On zh-short
find CPU rose 9.1%, is_match 2.5%. Even without probing, the ordinary
26-word dictionary rose from 518 to 545 and 470 to 487 instructions
respectively. Isolate the long-input offset handling from short calls
before drawing conclusions about complete-result policies.
