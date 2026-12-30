# Reusing exact evidence before normalization

Start with 7dee6533 and the evidence harness in this commit. Run both
engines with this harness, the same locked bench profile and the pinned
data. When running a worker outside its source tree set
`MATCHER_BENCH_DATA` to the absolute path to `target/bench-data`.

The old evidence suite measured normalization on Chinese commands and
groups of ten commands. Only one of 512 source rows had a non-ASCII
normalization key. The long Chinese literal fixture used no transform.
To exercise ordinary edits, the evidence suite now reads the same
eight technical articles per partition in two ways. Keep the existing
rotations. Both dictionaries have 26 entries.

| Fixture | Vocabulary | Raw proof on dev | Raw proof on holdout |
|---|---|---:|---:|
| zh-long-links | Technical terms | 7/8 | 8/8 |
| zh-sparse-links | Commands | 0/8 | 1/8 |

Count one proof per document if any even index i has both words i
and (i+7) mod 26 as exact substrings and lacks word (i+13) mod 26.
A rule with a veto needs the entire input. When an exact rule succeeds,
a Boolean query can skip checking for edits. Listing all IDs still needs
the other scope. A nonempty substitution consisting entirely of ASCII
can only separate keys when all bytes of every key are non-ASCII and
no transformed boundary guard needs the neighboring character.

These documents informed the design during the preceding cutoff trials.
Keep both partitions as regression tests. Use independent inputs for
transfer claims. The two dictionaries estimate sensitivity to raw proof
frequency and have no assigned traffic weights.

```bash
python3 scripts/perf/native_pair.py "$before" "$after" "$out" \
  --pairs 5 --blocks 4 --ms 7 --cpu 2 \
  evidence{,-holdout}/{zh-long,zh-sparse,zh-short,zh-medium,bank-medium,en-medium,en-long}-links/{is_match,match_ids_into,batch_is_match,batch_match_ids}
```

Repeat with binary order reversed on CPU 3 and invert the second
cost ratio. Each pair checks document count and digest.
