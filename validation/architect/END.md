# End review of 3218111 and scoped anchor delivery

**Promote the scoped early proof with the IdScan representation if the final build passes the ordinary controls and correctness checks. Stop there.** I found no further high-value general change backed by these results. The compiler already identifies a suitable class of plans. The improvement depends on a positive conjunction becoming final during the scan, without a veto. It works across languages, term order, different numbers of partners, frequency ranges and counted terms. Its incidence in production is unknown.

## Single queries first

I compared horizon-core with horizon-scoped using the matched controls. Changes are geometric mean CPU time per API/fixture cell. Lower and higher count cells clearing both clock drift references in both process pairs.

| Scoped versus 3218111 | Cells | CPU | Lower | Higher |
|---|---:|---:|---:|---:|
| General is_match and find_any | 144 | −13.7% | 55 | 2 |
| General match_ids_into | 72 | −0.7% | 2 | 0 |
| Extra is_match and find_any | 72 | +1.0% | 0 | 1 |
| Built-in is_match and find_any | 66 | +1.2% | 2 | 7 |
| Built-in match_ids_into | 33 | +0.6% | 0 | 1 |
| Notify is_match and find_any | 108 | −2.0% | 4 | 2 |
| Built-in batch witnesses | 46 | +1.5% | 0 | 5 |
| Notify batch witnesses | 108 | −2.8% | 7 | 2 |

Every long general positive witness cell improved beyond drift. Mean changes for common, one scarcer partner and three terms were −61.9%, −28.3% and −23.8%. The corresponding medium changes were −15.4%, −6.7% and +1.1%. Short general witnesses cost 0.9% more. Veto-only across lengths changed −0.5%. Extra long cost 2.9% more. The earlier front trial cost 20.4% more across Extra and 30.7% more on long inputs.

A source-level check explains the sensitivity. I searched the generated raw terms in each document. Among unvetoed rules I counted documents where the first end of the unique partner strictly followed the first end of every other required term within 384 bytes. This held on 67, 27 and 11 of the 110 long documents for common, scarce and three respectively. It held on only 1, 0 and 0 of the same texts for the less frequent Extra topics, specific and three. These counts estimate opportunities for early return. Lane order, ties and prefix skipping can change actual delivery. The two panels reuse texts and construct rules from training vocabulary. They test sensitivity to rule choices.

The narrower dispatch matters. Tiled added 35.6% CPU across the 30 non-German Notify logic witness cells. Scoped added 0.7%, with no repeat direction. Across all 102 single Notify cells outside German logic, scoped added 0.6%, also with no repeat direction. German logic is the one dictionary expected to qualify in history/logic.tsv. German long saved about 73%, medium saved 14–16%, and short cost 7–15% more. The separate anchor-only rerun confirmed both signs. These panels share the same logic fixtures. Tiled's roughly fivefold cost on matrix/compound-dense disappeared. Scoped still added 6–7% on matrix/shared-anchor-dense including exhaustive IDs, and 5–6% on mixed-rules/1024-t25-sparse witnesses. Treat these as costs until the chosen binary has been checked.

The subsequent IdScan delivery run on anchor-diverse supplies stronger support for generality. Long counted conjunctions saved 26.0% single and 26.9% batch on is_match, with all six languages clearing drift in each mode. Inverted conjunctions saved 60.1% and 59.2%. Reversing terms largely recycles the common shape. Singleton mixtures added 1.7% and 1.8% across lengths. Veto-only and exhaustive IDs stayed close to baseline. The enum records immediate, progressive and buffered delivery explicitly.

## Correctness and remaining decisions

Keep the monotone proof local to witness calls. Threshold completion plus all required partners and absence of vetoes suffices. If the anchor arrives first, retain the nomination for the final sweep. begin_terms clears residual nominations after an early exit. Keep the original live scanner for immediate witnesses and the original exhaustive route. The first small block must preserve end ownership through overlap and replay. Test a counted crossing of the 384-byte boundary, suffixes at the same end, an overflowing later block, a late veto and reuse after early return. Update both early_witness field assertions in tests/unit/compiler/anchors.rs for IdScan.

Across the six original language panels including the additional single APIs, 5036736 to 3218111 saved 23.4% CPU on 1,008 single cells and 24.5% on 720 batch cells. The built-in panels saved 2.6% and 1.5%. Large dictionaries saved 9.7% single but just 0.5% batch. The three-pair spread check still showed large single find costs up 3.2%, 3.7% and 6.0% from short to long, with one repeat increase. Short frequent English batch witnesses rose 15–19%. These residuals warrant disclosure. The early normalized find trials in REVIEW.md traded common hits for substantial miss costs.

Retain large-dictionary batch routing. In the earlier horizon-stage wider pilot against collecting rows with the same result lifetime, every short cell favored interleaving. Medium and long batch witnesses saved 31–36%. Medium batch_match_ids saved 7.6%, long saved 0.7%, and batch_find_all changed +0.2% and −1.5%. Ordered batch_find changed −0.1% and +3.0%, with two Dutch increases of about 5%. The modest gap in the integrated large-dictionary comparison gives no reason to switch these cases to rows.

I recomputed from the fresh, confirm, fresh-more, confirm-more, singles and batch runs, the wider and spread samples, and the paired tiled, scoped and delivery samples using scripts/perf/native_report.py. I checked paired schedules, proofs and units. Scoped used CPU 2, two process pairs, four alternating blocks and 3 ms calibration. The control CPU drift references ranged from 3.2% to 6.4%. These are descriptive comparisons. The selection reuses fixtures, related APIs and exploratory decisions. No traffic weights, additional benchmark workers or builds were used for this review.
