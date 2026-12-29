# Independent review of sinks-all against 59ba90e4

**Recommendation.** Keep selective raw batch sharing. Keep the terminal proof, subject to a check of the broader inlining change. I found no correctness blocker or new unsafe code. I would hold the exact combined build until checking the mixed-expression losses below. I inspected the patch, sources, existing workers and archived measurements without running new builds or benchmarks.

## Shared raw terms

- The new route requires an eligible complete DFA, a nonempty limit table, exact raw text and no ASCII folding. A folded hit can fail an individual raw spelling check, so that exclusion matters. Other rows retain their fallback. The shared ID consumer runs only for unguarded presence rules. It resets seen patterns per document. Guarded or counted dictionaries with a limit table retain ordinary ID evaluation.
- Positional rows use the ordinary `position_hits` consumer with identity source mapping. Each row resets positions, pattern marks and the term epoch, including short rows. At 64 bytes and above, a route can stop dispatching a fixed, unguarded spelling after the largest subscriber threshold, including negative subscribers. The threshold-reaching hit is delivered. Later occurrences of that spelling start later. Other spellings can still improve a fact, and any guarded posting prevents routing that spelling.
- Only direct proofs take the batch horizon. Once every distinct condition has crossed at end E, a later hit ending at or beyond E plus the maximum spelling length starts at or after E. It cannot improve an existing earlier anchor. Saved outputs and the resumed scan preserve end order and propagate the break. Negative rules keep scanning. Ordinary single-view deferred veto handling remains intact. Groups without limits still use their previous consumer.
- The added expectations and failed-guard case in `next/join` cover the risk that both sides of a parity test share a bug. All 14 batch tests passed in `guarded-batch.log`.

Integrated CPU changes in `next/results` were −15.93% on challenge-real, −12.73% on support, −4.09% on repeat and +0.04% on small. Independent select-only results in `batch/unified/packet` support the first two gains. Novel short proofs were +0.52%, with two ID outliers. Retain the small ordinary consumer. The broader variants cost more on short inputs.

## Terminal reports

A direct output has the full state's UTF-8 byte depth. The previous refinement loop already stopped on this equality. A longer same-start match ends later, and a proper suffix starts later. An inherited output retains the actual state, preserving earlier live starts even when a leaf shares its failure row. Sparse reports stay live. Only normalized walks can signal projection. The enum is clear and costs four extra bytes per accepting record here, outside the 2 MiB transition budget.

On the 45 unseen fixtures terminal-only improved find by 9.44% CPU and batch_find by 9.79%. All nine historical losses in `main/release-loss.txt` had lower paired CPU medians against 59ba90e4, eight clearing both clock screens. This does not establish recovery against c85ef090.

The same patch inlines `Rows::walk`. Existing binaries show the Boolean loop moved into `Index::first_pattern`. Boolean CPU rose 2.74% single and 1.89% batch, with repeated Tamil losses. More concerning, 39 of 40 flagged integrated natural-other losses were Arabic or Hebrew. Regrouping by language gave +5.12% and +7.34% CPU respectively across 72 cells each. Recheck those panels with the original inlining policy and isolated components before choosing a build. The evidence does not establish a cause.
