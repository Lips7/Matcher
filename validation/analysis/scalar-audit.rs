#[test]
fn single_row_diagnostic() {
    use std::fs::read_to_string;
    use std::path::PathBuf;
    let scratch_root = std::env::var_os("MATCHER_SCRATCH").map_or_else(|| PathBuf::from("/workspace/scratch"), PathBuf::from);
    println!("panel\tcase\tscanner\trows\tunder64\teligible\tids\tzero\tone\ttwoFour\tmore\tends\teligible64_127\tzero64_127");
    let mut scratch = crate::query::Scratch::new();
    let mut got = Vec::new();
    let mut expected = Vec::new();
    let mut ids = Vec::new();
    for (panel, seed) in [
        ("mixed", "continuum/unstable/novel"),
        ("raw", "ongoing/batch/raw"),
        ("ordinary", "horizon/scope-log/ordinary"),
        ("fresh", "flow/data"),
        ("confirm", "flow/confirm-log/work/data"),
        ("hold", "horizon/hold/data"),
        ("support", "ongoing/batch/challenge/data"),
        ("natural", "rethink/mine/compounds"),
    ] {
        let root = scratch_root.join(seed).join("external");
        for line in read_to_string(root.join("index.tsv")).unwrap().lines() {
            let fields = line.split('\t').collect::<Vec<_>>();
            let [case, family, rows, _] = fields[..] else { unreachable!() };
            if !matches!(family, "mixed" | "expression") || (panel != "support" && !case.contains("-short-")) { continue; }
            let words = read_to_string(root.join(format!("{case}.rules"))).unwrap();
            let rows = rows.parse::<usize>().unwrap();
            let docs = read_to_string(root.join(format!("{case}.docs"))).unwrap();
            assert_eq!(docs.lines().count(), rows);
            let m = words.lines().enumerate().fold(Matcher::builder(), |b,(i,word)| {
                let transform = if family=="mixed" && i%2==1 { Transform::NORMALIZE } else { Transform::NONE };
                b.add_expression(i as u32, transform, word)
            }).build().unwrap();
            let c = &m.compiled;
            let candidate = c.row_index::<true>();
            let removable = c.row_index::<false>().is_some();
            let scanner = if let Some((g,_)) = candidate {
                if !g.ascii_folded { "raw" } else if g.raw_words.is_empty() { "stable" } else { "remap" }
            } else if let Some(g) = c.combined_index().or_else(|| if let [g] = c.groups.as_slice() {Some(g)} else {None}) {
                if g.quads.is_some() { "quads" } else if !g.limits.is_empty() { "limits" }
                else if g.local_anchors().is_some() { "anchors" }
                else if g.index.dfa().is_none() { "other-index" }
                else if g.index.batch_dfa().is_none() { "filtered" } else { "other" }
            } else { "separate" };
            let mut eligible = 0; let mut small = 0; let mut id_count = 0; let mut n_ends = 0;
            let mut counts = [0; 4]; let mut medium = 0; let mut sparse = 0;
            for text in docs.lines() {
                if text.len()>=128 || text.is_empty() {continue;}
                if text.len()<64 {small+=1;}
                let mut row_eligible=false;
                if let Some((g,_)) = candidate.as_ref() {
                    let aligned = !g.ascii_folded || crate::views::only_ascii_case_changes(text);
                    if aligned && !(g.requires_non_ascii && text.is_ascii()) {
                        let dfa = g.index.dfa().unwrap();
                        let mut state = 0;
                        let mut ends = 0;
                        for b in text.bytes() {
                            state=dfa.next_state(state,b);
                            ends+=usize::from(dfa.is_match(state));
                        }
                        if text.len()<64 {
                            row_eligible=true;
                            eligible+=1; id_count+=usize::from(removable); n_ends+=ends;
                            counts[match ends {0=>0,1=>1,2..=4=>2,_=>3}]+=1;
                        } else {
                            medium+=1; sparse+=usize::from(ends==0);
                        }
                    }
                }
                if text.len()>=64 || !row_eligible {continue;}
                expected.clear();
                c.all_positions(text, &mut scratch, &mut expected);
                expected.sort_unstable_by_key(|h| h.id);
                let first=expected.iter().min_by_key(|h| (h.start,h.end,h.id)).copied();
                assert_eq!(m.find(text),first,"{case} {text:?}");
                m.find_all_into(text, &mut got);
                got.sort_unstable_by_key(|h| h.id);
                assert_eq!(got,expected,"{case} {text:?}");
                m.match_ids_into(text, &mut ids);
                ids.sort_unstable();
                assert!(ids.iter().copied().eq(expected.iter().map(|h| h.id)),"{case} {text:?}");
            }
            println!("{panel}\t{case}\t{scanner}\t{rows}\t{small}\t{eligible}\t{id_count}\t{}\t{}\t{}\t{}\t{n_ends}\t{medium}\t{sparse}",counts[0],counts[1],counts[2],counts[3]);
        }
    }
}
