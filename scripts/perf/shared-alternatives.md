# Shared alternatives in complete queries

Base fff79d70. The original normalized-or-2 and normalized-or-4 cases
split the same vocabulary into two or four disjoint rules. This tests
how soon ID collection can finish. It does not test a spelling notifying
multiple rules or the cost of maintaining many incomplete rule results.

For normalized-shared-or-N use the existing N-word dictionary and form
one rule per word, pairing it with the next word around a ring. Each
word feeds two rules. These are controlled dictionary shapes over
natural inputs. They provide no estimate of production rule frequencies.
Keep the original direct dictionaries as independent controls.

Build the profile bench with the same evidence.rs on both revisions.
Use native_pair.py on one CPU with both binary orders, three process
pairs, four blocks and four milliseconds per block. Run the following
selectors using Bash brace expansion.

```bash
evidence_cells=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{direct,or-2,or-4,shared-or-16,shared-or-64,shared-or-256}/{match_ids_into,find_all_into})
batch_cells=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{direct,or-2,shared-or-64}/{batch_match_ids,batch_find_all})
long_cells=(evidence{,-holdout}/{zh-long,zh-sparse,en-long}-normalized-{direct,or-2,shared-or-64}/{find,match_ids_into,find_all_into})
```

Check signatures and combine with native_report.swapped_runs and
cost_mix, replay disabled, separately for each source, API and rule
family. For holdout instruction counts run five passes minus one under
Callgrind on direct, or-2 and shared-or-64. Compare identical proof
signatures before dividing by four times the row count. The emulated
backend can use different vector instructions from the native runner.

A first prototype checked both output type and posting cardinality
inside the spelling visitor. Compared with the previous profile binary,
bank-short direct ID CPU rose 5.3%. Moving the output choice to an outer
closure with a second sparse set for OR IDs saved 15.2% ID and 34.0%
position CPU on Chinese short shared rules, but direct queries cost
14.0% and 13.0% more. On holdout direct IDs the latter increased
simulated instructions per query from 556 to 603. Reject both versions.
