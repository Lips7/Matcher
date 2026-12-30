# Membership costs on short rows

Compare to 8e766fb5 with identical bench sources. Use the paired
procedure in [shared alternatives](shared-alternatives.md).
Use both corpus partitions and both binary orders. Run these Bash
selectors and pass the forward and reverse TSV files to
native_report.swapped_runs and the baseline binary supplied by name.

```bash
widths=(evidence{,-holdout}/{bank-short,zh-short,bank-medium,zh-medium,en-medium}-normalized-{shared-or-64,shared-or-65,shared-or-256,reversed-or-256,shared-or-1024,reversed-or-1024}/{match_ids_into,find_all_into})
short=(evidence{,-holdout}/{bank-short,zh-short,bank-medium,zh-medium,en-medium}-{normalized-direct,normalized-or-2,normalized-or-4,normalized-or-25,normalized-shared-or-64,raw-only-or-4,raw-only-or-25}/{match_ids_into,find_all_into})
```

Use four milliseconds per block for widths and five for short.
Reversing the public IDs changes the internal rule ordinals because
the compiler sorts the input by ID. The vocabulary, pairings and number
of subscribers do not change. Compare proofs within each selector.
Swapping the order of insertion alone would leave those ordinals intact.

## Alternatives

* With only one subscriber per spelling, a prototype sent every hit
  to the ID set directly. This saved 4.6% CPU on English prose or-2
  but cost 12.3% on or-25 relative to a collector using four local
  words for each set. A previously seen rule can still have other
  spellings whose suffixes introduce new rules. Keep two separate sets.
* Selecting a single word only when the entire key range fits helped
  small dictionaries. At 256 shared rules the same approach cost
  4.5% more CPU on English prose IDs in the first comparison.
* Four words per set saved 16–18% CPU on English prose IDs with 256
  rules in either order. It also raised CPU on short banking OR IDs
  by 7% and short Chinese raw or-4 IDs by 13% in that build.

## Single local word

Keep membership for ordinals 0 through 63 in a local word. Use the
existing sparse set for higher keys, retaining its four inline entries
before promotion to the generation bitmap. No extra allocation is
required. The two key spaces remain independent. The spelling range is
local to the selected view and the ID range covers the whole dictionary.

Measured against the baseline with the same 1024-word harness.
Each cell is the percentage change in paired CPU / wall cost per row,
aggregated with native_report.cost_mix (replay disabled). OR combines
2, 4 and 25 normalized rules. Shared uses 64 overlapping rules.

| Source | OR IDs | OR positions | Shared IDs | Shared positions |
| --- | ---: | ---: | ---: | ---: |
| Chinese short | -8.7/-9.4 | -4.6/-7.8 | -10.1/-11.5 | -3.6/-14.1 |
| Banking short | -3.3/-2.7 | -0.5/-1.9 | -6.6/-4.0 | -1.6/-1.6 |
| Chinese medium | -9.7/-10.0 | -4.6/-4.5 | -15.3/-15.4 | -4.1/-4.1 |
| Banking medium | -7.5/-7.8 | -4.5/-2.7 | -10.8/-10.9 | -5.2/-5.4 |
| English prose medium | -13.5/-13.0 | -11.1/-10.2 | -17.8/-16.6 | -9.9/-14.6 |

Short-row timing is sensitive to the build. Before extending the
harness, the same implementation saved only 1% on Chinese short OR IDs.
Callgrind on held-out or-2 showed 576 to 562 instructions per row
and shared-64 showed 618 to 594. On English prose shared-64 the
count fell from 12,665 to 10,771. Do not extrapolate the timing table
to all dictionaries. English prose ID changes at widths 64 and 65
were -13.9% and -14.1%. At 1024 they were -4.5% with the frequent
core first and +4.4% with reversed IDs. At 256 they were -1.8% and
+6.4%. The reversed case intentionally pushes frequent ordinals
into the sparse path while retaining exactly the same hit counts.

## Countercheck and follow-up

A prototype let the first hit select the aligned 64-key window in
each set. It reduced English prose ID cost for reversed 256 and
1024 rules by 1.2% and 2.8% against baseline. Positions rose 4–7%
at both widths and in both orders. The rule and spelling sets have
different locality. Compiled rule ordinals follow public IDs, whereas
the compiler assigns spelling ordinals in sorted spelling order.
A useful next experiment is to vary only the rule set. Keep ordinary
position and direct queries as controls and measure the additional
state on empty rows. Four fixed words moved the same problem to
1024 rules, with +8.4% ID CPU in reversed English prose.

For an end-to-end check, compare the final binary against the older
b0930358 harness on common selectors, omitting raw-only, bank-medium
and the extra width cases. Chinese short OR ID CPU measured -1.5%,
shared-64 -3.4%, OR positions +1.4%. This older comparison includes
the early completion changes and a different bench build. Only the
same-harness comparisons above isolate the membership change.

The follow-up changed only the rule set. Relative to 4779abc1,
letting the first rule choose its aligned 64-key window saved 9.8%
and 9.5% CPU on English prose reversed 256 and 1024 IDs. It raised
Chinese short normalized OR IDs by 4.8% and short shared-64 IDs
by 3.9%. Banking short or-2 instructions rose from 1,099 to 1,134.
Keep the fixed word and stop tuning the window. The next question
is whether each compiled spelling can merge its subscribers into
an ID proof directly, while wide dictionaries retain sparse lists.
Test both repeated hits and rare hits, preserving full-dictionary
ordinals in reduced ASCII groups.

## Rechecking the high ordinals

Use 52a5efba as the baseline and the spread selectors from
[literal masks](literal-masks.md#counterchecks-on-the-wider-harness).
Run three process pairs, four 4 ms blocks and both worker orders.
Pool the two corpus partitions with native_report.cost_mix and replay
disabled. Check small alternatives and pure literal queries separately.

```bash
controls=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{direct,direct-256,or-2,shared-or-64}/{match_ids_into,find_all_into})
```

* Keeping the low word and growing a generation bitmap on the first
  higher key reduced spread CPU by 4.4% for IDs and 3.1% for positions.
  English medium shared-256 IDs took 11,199 simulated instructions per
  row, down from 11,707. Banking short direct-256 went the other way.
  CPU rose 11.1% and 8.0% for IDs and positions. A second pass at 10 ms
  per block measured +8.5% and +6.9%, with both instruction counts up
  about 1.9%. An isolated high key can also retain scratch proportional
  to the largest ordinal on every worker.
* Caching four tagged bitmap words before falling back on collisions
  cost 8.8% and 6.1% more CPU on spread. Storing a rule ID in one of
  64 scratch slots and checking collisions separately saved 2.5% on
  spread IDs but cost 4.0% on banking short IDs.
* Growing only the rule bitmap saved 1.9% CPU and 2.3% wall on spread
  IDs. Positions, whose algorithm did not change, rose 1.6% and 1.5%.
  The strongest gain was scattered IDs at 4.7% CPU. This alone gives
  little reason to change the sparse allocation policy.

The disjoint pairs give each spelling exactly one subscriber. The
original construction also assigns the first 26 vocabulary entries to
the first 13 rule ordinals. That places the entire frequent core inside
one local word. Check the same pairings in descending and permuted ID
order before attributing gains to the removal of spelling membership.
Use identical bench sources for both binaries.

```bash
orders=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{disjoint,descending,shuffled}-or-{256,1024}/{match_ids_into,find_all_into})
```
