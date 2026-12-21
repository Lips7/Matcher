use matcher_rs::Matcher;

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

fn keys<'a>(matcher: &'a Matcher, results: &[u32]) -> Vec<(u32, &'a str)> {
    let mut keys: Vec<_> = results
        .iter()
        .map(|&id| (id, matcher.rule(id).unwrap().expression))
        .collect();
    keys.sort_unstable();
    keys
}

pub fn validate(matcher: &Matcher, docs: &[&str]) -> Stats {
    let batch_exists = matcher.batch_is_match(docs);
    let batch_results = matcher.batch_match_ids(docs);
    let batch_any = matcher.batch_find_any(docs);
    let batch_first = matcher.batch_find(docs);
    let batch_positions = matcher.batch_find_all(docs);
    assert_eq!(batch_positions.len(), docs.len());
    #[cfg(feature = "parallel")]
    assert_eq!(matcher.par_batch_find_all(docs), batch_positions);
    assert_eq!(batch_exists.len(), docs.len());
    assert_eq!(batch_results.len(), docs.len());
    assert_eq!(batch_any.len(), docs.len());
    assert_eq!(batch_first.len(), docs.len());
    #[cfg(feature = "parallel")]
    let (parallel_exists, parallel_results, parallel_any, parallel_first) = (
        matcher.par_batch_is_match(docs),
        matcher.par_batch_match_ids(docs),
        matcher.par_batch_find_any(docs),
        matcher.par_batch_find(docs),
    );
    #[cfg(feature = "parallel")]
    {
        assert_eq!(parallel_exists.len(), docs.len());
        assert_eq!(parallel_results.len(), docs.len());
        assert_eq!(parallel_any.len(), docs.len());
        assert_eq!(parallel_first.len(), docs.len());
    }
    let mut stats = Stats {
        bytes: 0,
        matching_docs: 0,
        hits: 0,
        fingerprint: 0xcbf29ce484222325,
    };
    let mut reused = Vec::new();
    for (i, &doc) in docs.iter().enumerate() {
        let all = matcher.match_ids(doc);
        let sorted = keys(matcher, &all);
        let exists = !all.is_empty();
        assert_eq!(matcher.is_match(doc), exists, "is_match at {i}");
        assert_eq!(batch_exists[i], exists, "batch_is_match at {i}");
        assert_eq!(
            keys(matcher, &batch_results[i]),
            sorted,
            "batch_match_ids at {i}"
        );
        assert_eq!(batch_any[i].is_some(), exists, "batch_find_any at {i}");
        if let Some(hit) = &batch_any[i] {
            assert!(all.contains(hit), "batch_find_any at {i}");
        }
        if let Some(hit) = matcher.find_any(doc) {
            assert!(all.contains(&hit), "find_any at {i}");
        } else {
            assert!(!exists, "find_any at {i}");
        }
        let first = matcher.find(doc);
        assert_eq!(batch_first[i], first, "batch_find at {i}");
        let positions = &batch_positions[i];
        assert_eq!(matcher.find_all(doc), *positions, "batch_find_all at {i}");
        assert_eq!(positions.len(), all.len());
        let mut ids: Vec<_> = positions
            .iter()
            .map(|hit| {
                assert!(hit.start < hit.end && doc.get(hit.range()).is_some());
                hit.id
            })
            .collect();
        ids.sort_unstable();
        assert!(ids.windows(2).all(|pair| pair[0] != pair[1]));
        assert!(
            ids.iter().copied().eq(sorted.iter().map(|x| x.0)),
            "proof IDs at {i}"
        );
        assert_eq!(
            positions
                .iter()
                .min_by_key(|m| (
                    m.start,
                    m.end,
                    matcher.rule(m.id).unwrap().transform.bits(),
                    m.id
                ))
                .copied(),
            first,
            "position winner at {i}"
        );
        #[cfg(feature = "parallel")]
        {
            assert_eq!(parallel_exists[i], exists, "par_batch_is_match at {i}");
            assert_eq!(
                keys(matcher, &parallel_results[i]),
                sorted,
                "par_batch_match_ids at {i}"
            );
            assert_eq!(
                parallel_any[i].is_some(),
                exists,
                "par_batch_find_any at {i}"
            );
            if let Some(hit) = &parallel_any[i] {
                assert!(all.contains(hit), "par_batch_find_any at {i}");
            }
            assert_eq!(parallel_first[i], first, "par_batch_find at {i}");
        }
        assert_eq!(first.is_some(), exists, "find at {i}");
        hash(&mut stats.fingerprint, &(doc.len() as u64).to_le_bytes());
        hash(&mut stats.fingerprint, doc.as_bytes());
        hash(&mut stats.fingerprint, &(sorted.len() as u64).to_le_bytes());
        for &(id, word) in &sorted {
            hash(&mut stats.fingerprint, &id.to_le_bytes());
            hash(&mut stats.fingerprint, &(word.len() as u64).to_le_bytes());
            hash(&mut stats.fingerprint, word.as_bytes());
        }
        if let Some(hit) = first {
            assert!(all.contains(&hit.id), "first result at {i}");
            assert!(hit.start < hit.end && doc.get(hit.start..hit.end).is_some());
            hash(&mut stats.fingerprint, &hit.id.to_le_bytes());
            hash(&mut stats.fingerprint, &(hit.start as u64).to_le_bytes());
            hash(&mut stats.fingerprint, &(hit.end as u64).to_le_bytes());
        }
        reused.clear();
        matcher.match_ids_into(doc, &mut reused);
        assert_eq!(keys(matcher, &reused), sorted, "match_ids_into at {i}");
        stats.bytes += doc.len();
        stats.matching_docs += usize::from(exists);
        stats.hits += all.len();
    }
    stats
}
