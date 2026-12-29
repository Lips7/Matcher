# Use rule blocks to select position proofs

The detached trial is based on 32351e04e4a66b791b19a533964e01e17bae47d6 without rank11, bounds11 or views11. No build, measurement or worker execution ran here. recipes11.patch contains source, recipes11-tests.patch the two Rust tests and recipes11-all.patch both.

## Principle

Compile a representative positive bit for every fact with any positive use. Reuse the existing RuleBlocks and its bounded chains. If the current head has only veto bits, exchange the head payload with the first later word having a real positive bit. Keep the two next pointers in place. Membership, chain length and final masks stay unchanged. This costs a bounded postpass at construction and no new compiled allocation. It can change visit order for a shared fact with both signs, including on IDs.

Every required bit belongs exclusively to its fact. Missing lanes are supplied only at finalization. Therefore a nonzero intersection of the current head word and its real positive lanes proves that fact was already recorded in this scan. The complementary first-hit condition authorizes overwriting an old slot directly. A head with only veto bits after construction never requires a range, even if several veto facts can set the same lane. Inspecting one Evidence.negative would be incorrect because positive and veto edges can share the fact.

Only all-position queries that already admit joined ID masks enter this path. The u32 limit applies to original source bytes. Larger inputs keep the existing usize path. A normalized expansion can still make the view longer. All stored coordinates are absolute source endpoints from the existing raw, projected or scalar-prefix checks. The scan still applies guards and spelling checks independently to each target, preserves overlapping events and suppresses previously consumed ends at the projection cut. No additional scan or split-point logic is introduced.

For threshold one, a first hit writes a 12-byte source proof and updates the masks. Later alternatives can improve either endpoint. Counted conditions use the existing view-epoch counters, with the first approval initializing a provisional range. Only the threshold occurrence publishes a completed mask or veto. Later events continue to improve the earliest interval. Counts never cross unrelated views. A fresh complete scan resets touched masks and the usual term epoch. Uncounted scans need only the mask reset. The independent multi-view, batch row collector, first, ID and witness operations retain their original collectors. A batch fallback to one all-position call can enter this path.

At emission each selected four-bit field proves that all its positives have completed and that no veto did. The code reads only those positive fact slots. The sparse collector used an anchor (s, max(t, e)) for each counted condition with earliest interval (s, t) and completion e. Here the anchor is (s, t). Emission extends the earliest selected interval to E, the maximum of all required completion ends. For any tied start, max(E, minᵢ max(tᵢ, eᵢ)) = max(E, minᵢ tᵢ) because every eᵢ ≤ E. An earlier alternative can therefore still shorten a conjunction. Independent min-end updates also cover unordered uncounted probes.

## Why use full source coordinates

The width argument in ../structure/endpoint_oracle.py would allow deferring projection for many simple facts. It requires retaining the projection across the result loop or persisting separate representations on either side of a scalar cut. A mixed-width alternative can also tie only after projection. On ﬃx → ffix the expression ffix|i must select source bytes 0..3. Keeping the earliest normalized match would give 0..4. Using source pairs plus independent completion removes the sparse collector for all admitted widths and isolates the compiled-mask trial.

## Reach and cost

The structural test in ../structure counts 121 of 129 ordinary dictionaries and all 20 software mixes with mask-compatible conditions. Existing joint9 samples assign 2,637,471 of 2,737,624 ns of complete position CPU to that ordinary subset. The 96.3% figure covers whole calls. Actual joined planning, early exits, transforms and worker paths can reduce exposure. One in eight ordinary documents sampled by index and all software documents give the following model counts. These assume full walks and approximate retirement. The numbers have no timing interpretation.

| Family | Docs | Approved targets | Veto-only visits | True facts | Nominated rules | Winning rules |
|---|---:|---:|---:|---:|---:|---:|
| Ordinary short | 1,839 | 10,435 | 1,002 | 7,888 | 4,172 | 2,979 |
| Ordinary medium | 1,210 | 37,305 | 3,688 | 21,668 | 12,812 | 9,255 |
| Ordinary long | 324 | 42,044 | 5,347 | 26,945 | 17,292 | 12,631 |
| Case subset | 927 | 37,702 | 1,746 | 22,379 | 12,389 | 10,886 |
| Software | 3,156 | 36,190 | 9,873 | 26,097 | 12,746 | 6,729 |

The new hot path exchanges the sparse slot lookup and insertion, sparse count drain, nominations and veto checks for a mask read, any first-hit propagation and a dense fact write. A partial count still needs an anchor. No range write occurs on exclusively negative targets. Added dependent mask loads and cross-block fanout could outweigh those savings, especially on infrequent terms. Important controls include sparse high-index misses, many losing counts, repeated high-frequency conditions and the eight-word shared limit.

A Vec handle per Scratch and 12 bytes per slot up to the highest positive fact visited can remain allocated. At full coverage of the largest observed case, ordinary and software dictionaries their logical maxima are 9,216, 36,864 and 3,072 bytes respectively, before allocation slack. Counted hits also use the existing eight-byte Count array. The old sparse buffers can coexist after alternating query modes. A very sparse dictionary with one high-index proof can use more memory than its old index and single live entry. This matters on 32-bit targets too. No public limit, intrinsic, unsafe code or query cache is added.

## Replay

The generated oracle passed 420 incidence graphs, 3,990 payload exchanges, 147,524 arbitrary approved events and 2,100 repeated rows with 14,799 winners. It includes unordered threshold-one ends and tied starts or ends. It assumes existing spelling and guard acceptance. The Rust tests in the patch also exercise actual aliases, expansions, counts, cross-word positive and veto sharing and direct scratch reuse, with masks disabled on a reference matcher. Rust execution is for the parent workflow.

```sh
cd /workspace/scratch/ongoing/eleventh/recipes
python3 -B oracle.py | diff -u oracle.txt -
python3 -B impact.py | diff -u impact.txt -
git -C trial diff --check
git -C trial apply --cached --check ../recipes11-all.patch
git -C trial apply --reverse --check ../recipes11-all.patch
sha256sum --check manifest.sha256
```
