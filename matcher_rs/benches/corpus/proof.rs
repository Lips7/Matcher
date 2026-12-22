use matcher_rs::{Match, Matcher, RuleKind};

pub struct Stats {
    pub bytes: usize,
    pub matching_docs: usize,
    pub hits: usize,
    pub fingerprint: u64,
}

fn hash(state: &mut u64, bytes: &[u8]) {
    for &byte in bytes {
        *state = (*state ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
}

fn check_rows<T: std::fmt::Debug + Eq>(values: &[T], offsets: &[usize], rows: &[Vec<T>]) {
    assert_eq!(offsets.len(), rows.len() + 1);
    assert_eq!(offsets[0], 0);
    assert_eq!(offsets[rows.len()], values.len());
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(&values[offsets[i]..offsets[i + 1]], row, "flat row {i}");
    }
}

fn sort_hits(hits: &mut [Match]) {
    hits.sort_unstable_by_key(|hit| hit.id);
}

pub fn validate(matcher: &Matcher, docs: &[&str]) -> Stats {
    let exists = matcher.batch_is_match(docs);
    let first = matcher.batch_find(docs);
    let any = matcher.batch_find_any(docs);
    let mut ids = matcher.batch_match_ids(docs);
    let mut positions = matcher.batch_find_all(docs);
    for len in [
        exists.len(),
        first.len(),
        any.len(),
        ids.len(),
        positions.len(),
    ] {
        assert_eq!(len, docs.len());
    }
    for row in &mut ids {
        row.sort_unstable();
    }
    for row in &mut positions {
        sort_hits(row);
    }

    let mut flat_ids = Vec::new();
    let mut flat_hits = Vec::new();
    let mut offsets = Vec::new();
    for len in [docs.len(), docs.len() / 2] {
        matcher.batch_match_ids_into(&docs[..len], &mut flat_ids, &mut offsets);
        for range in offsets.windows(2) {
            flat_ids[range[0]..range[1]].sort_unstable();
        }
        check_rows(&flat_ids, &offsets, &ids[..len]);
        matcher.batch_find_all_into(&docs[..len], &mut flat_hits, &mut offsets);
        for range in offsets.windows(2) {
            sort_hits(&mut flat_hits[range[0]..range[1]]);
        }
        check_rows(&flat_hits, &offsets, &positions[..len]);
    }

    #[cfg(feature = "parallel")]
    let parallel_any = {
        assert_eq!(matcher.par_batch_is_match(docs), exists);
        assert_eq!(matcher.par_batch_find(docs), first);
        let mut results = matcher.par_batch_match_ids(docs);
        for row in &mut results {
            row.sort_unstable();
        }
        assert_eq!(results, ids);
        let mut hits = matcher.par_batch_find_all(docs);
        for row in &mut hits {
            sort_hits(row);
        }
        assert_eq!(hits, positions);
        let any = matcher.par_batch_find_any(docs);
        assert_eq!(any.len(), docs.len());
        any
    };

    let mut stats = Stats {
        bytes: 0,
        matching_docs: 0,
        hits: 0,
        fingerprint: 0xcbf29ce484222325,
    };
    for (i, &doc) in docs.iter().enumerate() {
        let mut all = matcher.match_ids(doc);
        all.sort_unstable();
        assert!(all.windows(2).all(|pair| pair[0] != pair[1]));
        assert_eq!(all, ids[i], "batch_match_ids at {i}");
        assert_eq!(exists[i], !all.is_empty());
        assert_eq!(matcher.is_match(doc), exists[i]);
        let check_any = |id: Option<u32>| match id {
            Some(id) => assert!(all.binary_search(&id).is_ok(), "invalid witness at {i}"),
            None => assert!(all.is_empty(), "missing witness at {i}"),
        };
        check_any(matcher.find_any(doc));
        check_any(any[i]);
        #[cfg(feature = "parallel")]
        check_any(parallel_any[i]);

        matcher.match_ids_into(doc, &mut flat_ids);
        flat_ids.sort_unstable();
        assert_eq!(flat_ids, all, "match_ids_into at {i}");

        let mut hits = matcher.find_all(doc);
        sort_hits(&mut hits);
        assert_eq!(hits, positions[i], "batch_find_all at {i}");

        matcher.find_all_into(doc, &mut flat_hits);
        sort_hits(&mut flat_hits);
        assert_eq!(flat_hits, hits, "find_all_into at {i}");
        assert!(hits.iter().map(|hit| hit.id).eq(all.iter().copied()));
        let winner = hits.iter().min_by_key(|m| (m.start, m.end, m.id)).copied();
        assert_eq!(matcher.find(doc), winner, "find at {i}");
        assert_eq!(first[i], winner, "batch_find at {i}");

        let fingerprint = &mut stats.fingerprint;
        hash(fingerprint, &(doc.len() as u64).to_le_bytes());
        hash(fingerprint, doc.as_bytes());
        hash(fingerprint, &(hits.len() as u64).to_le_bytes());
        for hit in hits {
            assert!(hit.start < hit.end && doc.get(hit.range()).is_some());
            let rule = matcher.rule(hit.id).unwrap();
            hash(fingerprint, &hit.id.to_le_bytes());
            hash(fingerprint, &(hit.start as u64).to_le_bytes());
            hash(fingerprint, &(hit.end as u64).to_le_bytes());
            hash(fingerprint, &rule.transform.bits().to_le_bytes());
            hash(
                fingerprint,
                &[match rule.kind {
                    RuleKind::Literal => 0,
                    RuleKind::Expression => 1,
                }],
            );
            hash(fingerprint, &(rule.text.len() as u64).to_le_bytes());
            hash(fingerprint, rule.text.as_bytes());
        }
        stats.bytes += doc.len();
        stats.matching_docs += usize::from(exists[i]);
        stats.hits += all.len();
    }
    stats
}
