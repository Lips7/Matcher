// Append to matcher_rs/tests/unit/compiler/input.rs on pages.patch with test-only counters.
// This uses the existing matcher compiler, syntax, and transforms. Enabling and
// disabling facts.masks on the same compiled dictionary isolates ID reduction.
#[test]
fn pages_differential_and_thread_local_reuse() {
    use crate::query::proof_audit::*;
    let mut exact = [[0usize; 3]; 2];
    let mut eligible_borrowed = [0usize; 2];
    let mut case_count = [0usize; 2];

    fn make(n: usize, family: usize) -> Matcher {
        let mut b = Matcher::builder();
        for i in (0..n).rev() {
            let norm = i % 2 == 1;
            let transform = if !norm {
                P::NONE
            } else if family == 8 {
                P::VARIANT
            } else {
                P::NORMALIZE
            };
            let k = i / 2;
            let x = format!("t{i:04}");
            let y = format!("p{i:04}");
            let z = format!("q{i:04}");
            let v = format!("v{i:04}");
            let rule = match family {
                // Presence only, independent terms, one to three requirements and multiple vetoes.
                0 => match k % 4 {
                    0 => format!("{x}~{v}"),
                    1 => format!("{x}&{y}~{v}"),
                    2 => format!("{x}&{y}&{z}~{v}~bad{i:04}"),
                    _ => format!("{x}&{z}"),
                },
                // Large shared facts, including one used both positively and negatively.
                1 => match k % 4 {
                    0 => format!(r"\bhot\b&{x}~\bstop\b"),
                    1 => format!(r"{x}~\bhot\b"),
                    2 => format!(r"\bhot\b|heat&{x}&{y}~\bstop\b"),
                    _ => format!(r"\bstop\b&{x}~halt"),
                },
                // Counts, overlap, exact caps and a positive threshold sharing a veto threshold.
                2 => match k % 5 {
                    0 => format!(r"\bhot\b&{x}&aa{{2,}}"),
                    1 => format!(r"\bhot\b&{x}&aa{{0,1}}"),
                    2 => format!(r"\bhot\b&{x}&s{{2}}"),
                    3 => format!(r"\bhot\b&{x}&a|ab{{2,3}}"),
                    _ => format!(r"\bhot\b&{x}&\bcat\b{{1,2}}"),
                },
                // Remapped alias spellings and normalization expansions.
                3 => match i % 10 {
                    0 => format!(r"ß|ss&{x}~END"),
                    1 => format!(r"s{{2,}}&{x}~end"),
                    2 => format!(r"\bCat\b&{x}~STOP"),
                    3 => format!(r"\bcat\b&{x}~stop"),
                    4 => format!(r"ＣＡＴ&{x}~Stop"),
                    5 => format!(r"cat|kit&{x}~stop"),
                    6 => format!(r"ﬃ&{x}~end"),
                    7 => format!(r"ffi&{x}~end"),
                    8 => format!(r"Ｓ&{x}~END"),
                    _ => format!(r"s&{x}~end"),
                },
                // Non-ASCII presence-only stable keys and mandatory non-ASCII rejection.
                4 => {
                    if k % 2 == 0 {
                        format!("猫{i:04}~狗{i:04}")
                    } else {
                        format!("猫{i:04}&鱼{i:04}")
                    }
                }
                // Repeated identical expressions nominate many rule IDs even with no unique terms.
                5 => match k % 4 {
                    0 => r"\bhot\b~\bstop\b".to_owned(),
                    1 => r"\bstop\b~\bhot\b".to_owned(),
                    2 => r"\bhot\b&\bstop\b~halt".to_owned(),
                    _ => r"\bhot\b&warm|heat~\bstop\b".to_owned(),
                },
                // No-veto expressions and positive lanes in all combinations.
                6 => match k % 3 {
                    0 => format!(r"\bhot\b&{x}"),
                    1 => format!(r"\bhot\b&{x}&{y}"),
                    _ => format!(r"\bhot\b|heat&{x}"),
                },
                // Scalar label remaps on both sides of a width change.
                7 => {
                    if norm {
                        format!(r"\bж\b&猫{i:04}~я")
                    } else {
                        format!(r"\bЖ\b&猫{i:04}~Я")
                    }
                }
                // Joined transforms other than ASCII case folding.
                8 => {
                    if norm {
                        format!(r"台湾|台&{x}~香港")
                    } else {
                        format!(r"台湾|台&{x}~香港")
                    }
                }
                // Outside the positive-lane cap.
                _ => format!(r"\bhot\b&{x}&{y}&{z}~{v}"),
            };
            b = b.add_expression(41 + 13 * i as u32, transform, rule);
        }
        let m = b.build().unwrap();
        assert_eq!(m.compiled.rule_count(), n, "family={family}");
        m
    }
    fn docs(n: usize, family: usize) -> Vec<String> {
        let mut all = String::from("hot cat aaa ss ß ＣＡＴ ﬃ Ж 台 台湾 ");
        let mut tail = String::new();
        let mut veto = String::new();
        for i in 0..n {
            all.push_str(&format!("t{i:04} p{i:04} q{i:04} 猫{i:04} 鱼{i:04} "));
            veto.push_str(&format!(" v{i:04} 狗{i:04}"));
            if i == n - 1 || [0, 1, 14, 15, 16, 17, 62, 63, 64, 65, 254, 255, 256, 257].contains(&i)
            {
                tail.push_str(&format!(" t{i:04} p{i:04} q{i:04} 猫{i:04} 鱼{i:04}"));
            }
        }
        let mut out = vec![
            all.clone(),
            String::new(),
            "nothing".into(),
            format!("{all}{veto} stop END STOP halt Я 香港"),
            "hot warm".into(),
            "HOT heat".into(),
            "hot stop".into(),
            "xhotx stop".into(),
            format!("hot Ж cat ß ﬃ 台{tail}"),
            format!("CAT ss Ｓ Ж 台湾{tail} STOP"),
            format!("hot aaa{tail}"),
            format!("hot aa{tail}"),
            format!("hot ss{tail}"),
            format!("{}hot cat ß Ж 台{tail}", ".".repeat(4091)),
            format!(
                "hot cat ＣＡＴ ﬃ Ž Ж ㍿ 台{tail}{} stop END halt Я 香港",
                ".".repeat(16521)
            ),
        ];
        for size in [
            15usize, 16, 17, 63, 64, 65, 127, 128, 129, 255, 256, 257, 511, 512, 513, 1023, 1024,
            1025, 4095, 4096, 4097,
        ] {
            let head = "hot ss Ж";
            out.push(format!(
                "{}{} ß t0000 p0000 cat ㍿ Ж 猫0000 {} stop",
                head,
                ".".repeat(size - head.len()),
                "hot ".repeat(3)
            ));
        }
        let mut seed = 17 + n * 911 + family * 13;
        let mut draw = |range: usize| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) % range
        };
        let common = [
            "hot",
            "HOT",
            "Hot",
            "xhot",
            "hotx",
            "heat",
            "warm",
            "halt",
            "stop",
            "STOP",
            "END",
            "end",
            "aa",
            "aaa",
            "ab",
            "s",
            "ß",
            "SS",
            "Ｓ",
            "ẞ",
            "ﬃ",
            "ffi",
            "cat",
            "Cat",
            "CAT",
            "ＣＡＴ",
            "kit",
            "㍿",
            "Ж",
            "ж",
            "Я",
            "я",
            "台",
            "臺灣",
            "台湾",
            "香港",
            "🙂",
        ];
        for row in 0..112 {
            let mut text = String::new();
            let i = draw(n);
            let count = 1 + draw(25);
            for j in 0..count {
                if j == row % count {
                    text.push_str(&format!(" t{i:04} p{i:04} q{i:04} 猫{i:04} 鱼{i:04} "));
                }
                if draw(6) == 0 {
                    let k = draw(n);
                    text.push_str(&format!(" t{k:04} v{i:04} 狗{i:04} "));
                } else {
                    text.push_str(common[draw(common.len())]);
                    text.push_str([" ", " ", "!", "_", "", "猫"][draw(6)]);
                }
            }
            out.push(text);
        }
        if n == 257 && (family == 5 || family == 1) {
            out.push(format!("{}{}", "hot ".repeat(1023), tail));
            out.push(format!("{}{} stop", "hot ".repeat(1025), tail));
        }
        out
    }
    let mut cases = Vec::new();
    let mut admitted_by_family = [0usize; 10];
    let mut remapped = 0;
    let mut scalar = 0;
    let mut borrowed = 0;
    let mut counts = 0;
    let mut joined = 0;
    for family in 0..10 {
        for n in [
            257usize, 15, 64, 16, 256, 63, 17, 65, 255, 31, 32, 33, 127, 128, 129, 2, 511, 512, 513,
        ] {
            let m = make(n, family);
            let c = &m.compiled;
            let active = c.facts.masks.is_some();
            case_count[active as usize]+=1;
            if let Some(g) = c.combined_index().or_else(||c.joint_fold()) {
                eligible_borrowed[active as usize]+=usize::from(g.presence_only && g.raw_words.is_empty() && !g.ascii_folded);
            }
            if active {
                admitted_by_family[family] += 1;
                joined += usize::from(c.joint_fold().is_some());
                let g = c.combined_index().or_else(|| c.joint_fold()).unwrap();
                remapped += usize::from(!g.raw_words.is_empty());
                scalar += usize::from(g.normalized.is_some());
                borrowed +=
                    usize::from(g.presence_only && g.raw_words.is_empty() && !g.ascii_folded);
                counts += usize::from(!g.uncounted);
            }
            assert_eq!(active, family < 9, "family={family} n={n}");
            if family == 9 {
                assert!(!active);
            }
            if n > 2 && n <= 64 && family < 7 {
                assert!(active, "n={n} family={family}");
            }
            cases.push((n, family, m, docs(n, family)));
        }
    }
    eprintln!(
        "admitted by family={admitted_by_family:?}, joint={joined}, remapped={remapped}, scalar={scalar}, potential borrowed={borrowed}, counted={counts}"
    );
    let mut actual = vec![u32::MAX];
    let mut queries = 0usize;
    let mut active_queries = 0usize;
    let mut batches = 0;
    let mut max_ids = 0;
    // Change dictionary, scope and size between calls. Reuse the same thread's
    // scratch through scalar calls, ordinary witness work and batch fallbacks.
    for round in 0..151 {
        for (n, family, m, rows) in &mut cases {
            let Some(text) = rows.get(round) else {
                continue;
            };
            queries += 1;
            let c = &m.compiled;
            let active = c.facts.masks.is_some();
            active_queries += usize::from(active && !text.is_empty());
            actual.push(u32::MAX);
            let before = EXACT.load(Relaxed);
            m.match_ids_into(text, &mut actual);
            let after = EXACT.load(Relaxed);
            assert!(after == before || after == before+1);
            exact[active as usize][0]+=1;
            exact[active as usize][1]+=after-before;
            if !actual.is_empty() { exact[active as usize][2]+=after-before; }
            actual.sort_unstable();
            let masks = Arc::get_mut(&mut m.compiled).unwrap().facts.masks.take();
            BYPASS.store(true, Relaxed);
            let mut ordinary = m.match_ids(text);
            BYPASS.store(false, Relaxed);
            assert_eq!(after, EXACT.load(Relaxed));
            Arc::get_mut(&mut m.compiled).unwrap().facts.masks = masks;
            ordinary.sort_unstable();
            assert_eq!(
                actual, ordinary,
                "ordinary n={n} family={family} row={round}"
            );
            let hits = m.find_all(text);
            let mut located = hits.iter().map(|hit| hit.id).collect::<Vec<_>>();
            located.sort_unstable();
            assert_eq!(
                actual, located,
                "positions n={n} family={family} row={round}"
            );
            max_ids = max_ids.max(actual.len());
            if round < 15 || round % 11 == 0 {
                let first = hits
                    .iter()
                    .min_by_key(|hit| (hit.start, hit.end, hit.id))
                    .copied();
                assert_eq!(
                    m.find(text),
                    first,
                    "first n={n} family={family} row={round}"
                );
                assert_eq!(m.is_match(text), !actual.is_empty());
                if let Some(id) = m.find_any(text) {
                    assert!(actual.contains(&id));
                } else {
                    assert!(actual.is_empty());
                }
            }
            if round == 0 || round == 35 {
                let texts = rows[round..round + 12]
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>();
                let mut batch = m.batch_match_ids(&texts);
                assert_eq!(batch.len(), texts.len());
                for (ids, &source) in batch.iter_mut().zip(&texts) {
                    ids.sort_unstable();
                    let mut ids2 = m.match_ids(source);
                    ids2.sort_unstable();
                    assert_eq!(*ids, ids2, "batch n={n} family={family}");
                }
                batches += 1;
            }
        }
    }
    assert!(max_ids >= 511);
    eprintln!("inactive,active dictionary counts={case_count:?}, potential exact={eligible_borrowed:?}");
    eprintln!("inactive,active [rows,exact path entered,exact with output]={exact:?}");
    assert!(exact[1][1]>0 && exact[1][2]>0);
    eprintln!("all API invocations exact={} shared skipped={} page walks={}",EXACT.load(Relaxed),SKIPS.load(Relaxed),WALKS.load(Relaxed));
    assert_eq!(exact[0][1],0);
    let mut b=Matcher::builder();
    for i in 0u32..1024 {
        b=b.add_expression(i, if i%2==0 {P::NONE} else {P::NORMALIZE}, format!(r"\bhot\b&tag{i:04}"));
    }
    let dense=b.build().unwrap();
    assert!(dense.compiled.facts.masks.is_some());
    WALKS.store(0,Relaxed);
    SKIPS.store(0,Relaxed);
    assert!(dense.match_ids(&"hot ".repeat(1000)).is_empty());
    eprintln!("dense 1024 subscribers, 1000 repetitions, zero winners: shared skipped={} page walks={}",SKIPS.load(Relaxed),WALKS.load(Relaxed));
    assert_eq!(SKIPS.load(Relaxed),1998);
    assert_eq!(WALKS.load(Relaxed),128);
    assert_eq!(dense.match_ids("hot tag1023"),[1023]);
    assert!(dense.match_ids("HOT tag1022").is_empty());

    eprintln!(
        "dictionaries={} rows={queries} active_nonempty={active_queries} batches={batches} max_ids={max_ids}",
        cases.len()
    );
}
