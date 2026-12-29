# Non-ASCII normalization oracle

`scalars.rs` compares a mixed NONE and NORMALIZE matcher with the union of two single-scope matchers. The latter cannot select the joined scalar scanner. Rule IDs are unique. The oracle compares the complete ID and proof sets, checks the first proof by source start, end and ID, and accepts any valid witness. It checks all five single queries, their batch equivalents and four caller-buffer variants. Seven hand-checked cases per dictionary independently pin guarded alpha source offsets, including 𝛂 → α and a late veto.

The fixed seed varies eight case pairs, one to seven raw spellings per normalized triple and eight rule configurations. Every key starts outside ASCII after folding. Both scopes include guards and raw spellings change under normalization. This public API test targets the new plan without inspecting private dispatch. The unit test `normalized_input_labels_preserve_source_guards_counts_and_replay` checks selection directly.

Examples include asymmetric ℃ and Ŀ neighbors, contributing ㍿ and ﬃ expansions, overlapping counts, conjunctions, vetoes, unmapped supplementary inputs and shuffled scratch reuse around the 128 and 384 byte thresholds. Longer rows also exercise fallback.

Run `./run-head 2>&1 | tee run-head.log` here with the original profiling workspace available. It pins CPU 2 at nice 10, locates the profiled release library from `batchlab/profile-ax-head.json`, logs its digest and compiles the standalone checker in a temporary directory.

The first generator draft incorrectly put a count on a veto. The rule-presence assertion caught this before comparisons began. I replaced it with an ordinary veto. The corrected run against bb6183af passed all 448 dictionaries and 200,704 document–dictionary pairs. The log records 606,607 reference proofs, 2,007,040 core comparisons, 802,816 buffer comparisons and 3,136 independent guard and source checks.
