# Compiling literal subscribers into rule sets

A common alternative costs two membership checks on a first occurrence.
The first check tracks spellings and the second tracks rules. Where the
selected group fits in one machine-independent 64-bit word, store the
set of local subscribers per spelling. Union is idempotent. This removes
both membership structures from short ID queries even if the vocabulary
is large. A retry can reuse the same word. Expand once through the
selected group's rule map. The public IDs and even the global rule
indices can exceed 63.

For positions, consume only new bits and map their interval once.
This needs the [first-interval proof](settled-alternatives.md).
Otherwise keep comparing intervals. Dense batch scans keep the word
on the row across refills. A zero delta cannot skip suffixes. For
example after `card` proves `card|bank`, a later `bank` still needs to
report `ank` for `ank|coin`. Deep nested suffixes can therefore cause
more callbacks than the spelling bitmap on repetitive input. No text
heuristic selects the plan.

The normal literal posting list now stores one global rule index per
subscription. Guard and count information needed by other plans remains
separate. On 64-bit targets reducing a literal subscription from two
words to one pays for the optional eight bytes per spelling in payload
space. There is also one boxed slice header per dictionary. The existing
table budget bounds the extra array. A group in a multi-view query may
build masks even when the final query uses ordinary postings.

## Reproduction

Compare the kernel at d9f498c4 with the new kernel using the
[paired procedure](shared-alternatives.md). The base profile binary
includes the 7e720729 harness. The final harness uses as_chunks for
the same fixed 64-word blocks. Use both orders, three pairs, four
blocks and 4 ms per block unless stated otherwise.

```bash
single=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,bank-medium,en-medium}-{normalized-direct,normalized-or-2,normalized-or-4,normalized-or-25,normalized-shared-or-64,normalized-shared-or-65,normalized-shared-or-256,raw-only-or-4,raw-only-or-25}/{match_ids_into,find_all_into})
ring=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,bank-medium,en-medium}-normalized-{shared-or-64,ring64-256,ring64-1024}/{match_ids_into,find_all_into,batch_match_ids,batch_find_all})
wide=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{shared-or-65,shared-or-256,reversed-or-256,shared-or-1024,reversed-or-1024}/{match_ids_into,find_all_into})
long=(evidence{,-holdout}/{zh-long,zh-sparse,en-long}-normalized-{direct,or-2,shared-or-64}/{find,find_all_into,match_ids_into})
```

Ring fixes the number of rules while growing the vocabulary. Each
spelling has two subscribers. Wide grows the number of rules and
spellings together. Both use constructed dictionaries on corpus rows.
No production traffic weights are implied.
