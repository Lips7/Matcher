# Seam compared with pages

Source and existing binary inspection only, on ef4d3fc5. I found no semantic difference between main/seam.patch (33d757606719e949) and main/pages.patch (b2937eeac6e537ef). The specialization leaves the compiler gate, page layout, shared bitmap, exact-view restrictions and final rule enumeration unchanged.

## Query contracts

Only exhaustive all with a mask table calls joined_proofs::<true>. It asks for IDs, resets lanes and advances the shared bitmap generation. Ordinary search and positional queries pass false. When every rule in a stable joint group has a veto, joined_proofs still converts Witness to Ids. The false constant survives the conversion, so accepted facts go to ordinary nominations and are available to is_match and find_any after the complete scan. The folded presence continuation explicitly uses false, and remapped scalar and byte continuations propagate their caller's constant. The borrowed shortcut requires the masked constant. No batch selection changed.

The public behavior looks preserved, but an incorrect future true instantiation would silently override an incompatible goal. The same goal override now occurs four times, and scan_folded carries three adjacent boolean constants. If retaining this form, assert the contract at the joined entry and use the caller's ID goal there. Avoid removing the leaf constants without checking code generation across the uninlined calls.

## Cost and simpler trial

The measured worker's executable .text grows from 2,406,918 bytes for pages to 2,517,814 for seam, an increase of 110,896 bytes or 4.6%. The scan_folded symbols grow from four bodies totaling 50,931 bytes to eight totaling 85,724. The four unmasked bodies have the same individual sizes as the polish baseline. The scalar-label and uncounted scanners each double in count. These figures come from size -A and nm -S -C on the existing profile-on-* workers. In the archived blind panels, pages and seam separately measured +3.58% and +1.01% CPU for all positions, +1.74% and +0.72% for boolean, and −8.12% and −11.25% for IDs versus polish. Those runs share a baseline and do not isolate every layout effect.

Try one smaller change to pages. Keep Goal::MaskedIds. Narrow accept_fact to a page-only method taking the compiled table and fact, returning unit. At the three delivery sites, leave positional work and threshold checks untouched, call that method only in the masked arm and restore the original direct ids.notify call in the ordinary arm. The exact borrowed branch can call the page method directly. This removes the generic propagation and four overrides, and keeps a single scanner family. The remaining cost is one predictable goal check per approved nonpositional hit. The pages worker currently has an out-of-line 573-byte accept_fact symbol with references in all scanner families, so this trial could remove calls from ordinary paths while limiting duplication. Verify by checking the resulting symbols and ordinary-query controls.

## Coverage

The existing joint_witness_requires_a_complete_scan_when_every_rule_has_a_veto test covers late transformed vetoes, sole winners and batch witnesses over several lengths. Reuse the pages differential with the seam patch applied to a fresh base and the pages instrumentation script. The script's exact-view and shared-page markers still match. It tests all-veto guards, counts, shared facts, remapped aliases, scratch reuse and an explicit ordinary reference. The prior pages result cannot verify the new generic wiring. No new run was requested here.
