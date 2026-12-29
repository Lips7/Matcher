# Independent review of stream.patch relative to c85ef090

No correctness blocker found by source inspection. I left the patch untouched.

## Shifted witness suffix

Only witnesses enter growing windows. For remapped inputs above the initial 128 bytes the new path requires the scalar index and a maximum normalized spelling width of 64 bytes. Rounding the initial overlap down to a UTF-8 boundary retains at most 64 + 4 + 3 = 71 source bytes. The first projected window contains at least 125 bytes whenever another window remains. It therefore advances past the triggering scalar. Earlier participating symbols preserve width. Any earlier irrelevant expansion terminates the matching run. The extra four bytes retain the preceding scalar for guards.

The scalar scanner already checked normalized right neighbors at ends exactly at the cut. The projection skips those old ends and defers all ends supplied by the final source scalar of each nonfinal window. On the next window, the previous source end minus one byte excludes every earlier scalar and admits all ends from that deferred scalar in order. With nonempty normalization, four source bytes per normalized byte plus the neighbor suffice. A zero skip still makes progress as the window doubles. Keeping source_base unchanged after subsequent skips is safe because these windows only prove IDs. A veto-bearing rule cannot supply an early witness.

## Dense transitions

Parent and failure states have strictly smaller byte depth. A leaf has an output and can reuse its failure row after delivering that output. Every nonroot internal row is positive. Zero remains the missing-edge marker. Reports retain the actual trie state for earliest-start refinement and preserve existing duplicate and suffix links. Suppressing callbacks on ordinary misses is safe for all current visitors. PROJECT still hands off at the source scalar start. Report count is bounded by the number of direct edges and thus by the cell budget. The 2 MiB cap covers cells only. Reports cost a further 12 bytes each, plus capacity, and construction needs temporary maps.

## Challenge

Use a nonmatching 64-byte term and an uppercase raw guard to force remapping. Give each tested rule its own dictionary with no other positive witness. Pad beyond 256 bytes, then use αα𝛂 so overlapping normalized αα ends straddle the projection cut. Check exact counts of one, two and three, then append a late veto after two growth steps. Place ㍿ exactly at the final source scalar of the shifted first window and vary the following character between underscore and space for a right-guarded 株式会社. Repeat with duplicate keys, suffixes and a multibyte scalar across the planned cut.
