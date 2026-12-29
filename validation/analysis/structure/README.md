# Compiled decisions in joined scans

The rank11 trial on 32351e04 uses existing masks for two-hit counts. A larger independent position plan is under ../recipes. No Rust builds, worker or timing jobs ran here.

## Why these decisions

The parser turns bounds into separate required and overflow facts. Layout interns an equal scope, alternative set with guards and threshold, independently of positive or negative role. A fact's actual uses come from Facts::conditions, after ordering the least shared positive first. A target's negative field alone cannot identify a veto-only fact. Remapping keeps one row per original spelling even where several rows share a normalized key. The comparison against the original raw spelling and the two scopes' boundary tests must precede any proof action.

For 129 ordinary mixed dictionaries the static census finds 61,448 rules, 89,673 distinct conditions, 1,638 shared conditions and 408 with both signs. Of the conditions, 14,625 have veto uses only. 13,473 require two occurrences and every one has a singleton positive representative in its head mask word. The masks fit structurally in 121 of 129 sets. The 87 containing counts account for 1,980,111 of 2,415,332 ns of complete-ID cost at historical joint9 medians, one document per cell. That includes the full query. All 20 software mixes have uncounted expressions and all 1,360 spelling rows there have both raw and transformed targets. They test scope handling and confound a private single-subscriber shortcut.

An offline lexical replay samples every eighth document in each ordinary fixture and all software documents. It models end-ordered complete evidence and the coarse retirement gate, independently of actual dispatch, worker exits, scalar prefixes and fallback. Of 153,723 ordinary spelling hits, 66,752 were retired in this model. 120,546 subscriber checks yielded 94,539 approvals including 14,418 counted approvals and only 3,378 completed counts. For positions, 67,069 facts were touched and 60,728 true, yielding 38,647 candidate rules and 27,781 winners. In the 27 folded case dictionaries no sampled long or medium row lacked a nominating proof. A mandatory-anchor pass followed by a full second walk would rarely avoid that walk. Merging simultaneous mask ORs before the existing multiword deduplication changes the upper estimate 83,660 → 78,023, and only 27,898 → 27,801 for natural texts. This alone looks weak.

The fifth-round perrule position trial admitted only private conditions and recorded full bounds even on eventual misses. Its single CPU was +0.38% overall. direct_slots was +0.86% while retaining full ranges and an independent touched list. The bounded four-bit ID masks were useful, −7.56% on 145 dictionaries, preserving sparse fallback beyond eight words per fact. The current trials reuse those compiled incidences. proof8 and joint9 reduced the cost of boundary classes and retired repeat spellings respectively. Neither substitutes for an actual proof at a qualifying first or second hit. See ../../fifth/package/validation/README.md, ../../ninth/resume/eighth.md and ../../ninth/joint-review.md.

## Rank two

A four-bit field has one to three real positive slots followed by zero to two missing positive slots and one veto slot. The missing slots are ORed in only at final emission. Thus (hit.bits << 1) & initial[hit.word] picks exactly the free slots immediately after a participating real positive bit in that word. A veto shifts to lane zero of the next field, always a required positive or unused. Every selected slot has exactly one possible owner. On the first approved hit, set those slots and mark a previously empty block touched. On the second, the adjacent real bits are absent, so the usual mask path publishes all uses, including shared words and vetoes. Later hits find their real bits present and cannot cross again. One-use veto-only facts, no-spare cases, higher thresholds and nonmask goals retain the existing counters as needed. Empty and partial words still clear on reuse. No extra storage is required. The risk is two dependent loads and early activation of a block for an incomplete pair.

rank11-all.patch combines rank11.patch and rank11-tests.patch. The Rust tests are unexecuted here. rank_oracle.py independently checked 504 incidence graphs, 2,520 reused rows and 214,994 events. endpoint_oracle.py checks width-wise proofs separately. On ﬃx → ffix the normalized rule ffix|i must yield source bytes 0..3, since the i starts at the same source position as ffix after folding. A single earliest view interval would yield 0..4.

## Replay

Run from /workspace/scratch/ongoing/eleventh/structure with the detached trial tree and staged archives in place. The parser is restricted to the staged grammar. It uses the saved Rust word-edge table with its hash checked. The richer rank and endpoint generators are separate from the document census. Counts concern model opportunities and carry no estimates of speed or production traffic.

```sh
python3 -B structure.py --stride 8 --rows rows.tsv > structure.txt
python3 -B recipe_cost.py > recipe_cost.txt
python3 -B summarize.py > summary.txt
python3 -B rank_oracle.py | diff -u rank_oracle.txt -
python3 -B endpoint_oracle.py | diff -u endpoint_oracle.txt -
git -C trial diff --check
git -C trial apply --cached --check ../rank11-all.patch
git -C trial apply --reverse --check ../rank11-all.patch
```
