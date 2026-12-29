# Offline replay

Run from /workspace/scratch/ongoing/eleventh/stream-review with the original scratch tree and repository. Every program reads staged data or completed TSV files. Nothing starts a Matcher process. The snapshots pin 68 variant and panel pairs, with 11,512 comparison cells and associated per-panel controls. Later completed panels do not enter these numbers. All Python calls require only the standard library and the repository report helper.

```sh
sha256sum --check SHA256SUMS
sha256sum --check inputs.sha256 --quiet
python3 -B routes.py | diff -u routes.tsv -
python3 -B collision.py
python3 -B adaptive.py
python3 -B aggregate.py | diff -u aggregate.txt -
python3 -B held.py | diff -u held.txt -
python3 -B scalar.py | diff -u scalar.txt -
python3 -B saved.py | diff -u saved.txt -
sha256sum --check SHA256SUMS
(cd pre && git apply --reverse --check ../adaptive11-initial.patch && git apply --check ../adaptive11-stack.patch)
(cd post && git apply --reverse --check ../adaptive11-stack.patch && git apply --reverse --check ../adaptive11-integrated.patch)
```

- routes.tsv covers 358 dictionary and width combinations. The prior structure table supplies only dictionary eligibility facts. All documents are rescanned as projected bytes for lexical work counts. Budget is padded DFA bytes. Table is physical row bytes. starts includes ASCII case expansion for folded keys. admit counts rows satisfying modeled scanner gates. An admit of zero can denote another plan. The software quad-tail exceptions are analyzed separately in held.txt. Columns and steps in routes.tsv use a single hypothetical long block and count occupied owned columns. Use collision.tsv for the actual 8 KiB split. The prior ASCII-folded admission list is limited to the staged active.tsv set.
- adaptive.tsv and collision.tsv contain 100 groups with candidate rows. adaptive.tsv records rows, total owned bytes and lexical ends, prefixes, direct dense rows, decisions after successful sparse blocks, first-prefix decisions, forced handoffs and dense bytes and ends. aggregate.txt reports one family per line. dShare and dEnds are the portions logged densely. replay measures duplicated sparse transition columns under the rejected restart design. collision.py excludes tiny tails that use ordinary replay.
- scalar.txt distinguishes raw length of at least 384 bytes from the projected length gate. For smaller remapped rows it counts rows with a possible PROJECT label, conditional on normalized trie construction.
- saved.tsv uses percentages. flag is −1 for a repeatable reduction and +1 for a repeatable increase by the native_report A/A drift rule. saved.txt also shows the fixture-balanced geometric means, estimated per-unit cost changes and flag counts. The controls include different binaries. They cannot exclude linker layout or scheduling as confounders.
- held.py reuses the filter construction in ../../tenth/general-count.py and exercises it on the staged VBMI mix128 groups. The cut is rounded to a scalar boundary as in Quads::visit. Held dictionary order is sorted by normalized key. Other backends can dispatch differently.
- adaptive11-initial.patch and adaptive11-integrated.patch are full alternatives, including tests, from the same lanes source and test blobs at 32351e04. The incremental source patch adaptive11-stack.patch goes after the initial version only. The two directories pre and post contain the affected files for patch application checks. Prior independent mask and split models are under ../stream-isa and ../stream-next.
