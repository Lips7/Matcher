# Query program architecture

See the [migration plan](../../QUERY-ARCHITECTURE.md) for the proof
required by each public operation. The fixed reference is 1ef40dba.
The adjacent comparison uses 91306381 with the shared compiler and
query changes. Candidate 850fa20e adds the representation split. The
merge at dca4bc0d has the same tree. The following test changes leave
the measured production code intact.

## Representation

The old rule store discriminated packed and general rules inside an
object that always contained general evaluation plans, groups and
facts. The new enum owns exactly one program. A packed remainder can
only be general. General evaluation has a direct slice of rules and no
unchecked conversion. Only the dispatch boundary needs to distinguish
the two programs. The two families still share the proof obligations
for their outputs.

| x86-64 type | Fixed bytes | Split bytes |
| --- | ---: | ---: |
| Compiled | 432 | 264 |
| PackedRules | 216 | 216 |
| Matcher | 8 | 8 |
| Scratch | 976 | 976 |
| Group | 48 | 48 |
| Dictionary | 576 | 576 |

These are inline sizes from the Rust compiler for this build. GeneralRules
is 264 bytes. The program saves 168 bytes per compiled object, including
a separately boxed general remainder when present. Cloning a Matcher
shares the object. Index allocations, strings and allocator overhead
are outside these figures.

## Design limits

* Emitting every verified occurrence into an intermediate collection
  would charge a boolean query for results it never reads. Static
  callbacks keep the early exit inside the scan.
* A position nominee can carry interval metadata that an ID query
  never needs. Keep those final reductions separate. Share the
  coverage decision and the count update where both are identical.
* Batch selection depends on input length, the available DFA and the
  answer requested. Keep scalar fallback available for every row.
  The [earlier prebinding experiment](query-attribution.md) found
  opposite effects by order for an additional packed fallback.
