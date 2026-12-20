use matcher_rs::{SimpleMatcher, SimpleResult};

pub struct Stats {
    pub bytes: usize,
    pub matching_docs: usize,
    pub hits: usize,
    pub fingerprint: u64,
}

pub fn record(split: &str, name: &str, docs: usize, stats: &Stats) -> String {
    format!(
        "{split}\t{name}\t{docs}\t{}\t{}\t{}\t{:016x}",
        stats.bytes, stats.matching_docs, stats.hits, stats.fingerprint
    )
}

pub fn check(record: &str) {
    assert!(
        include_str!("proofs.tsv")
            .lines()
            .any(|line| line == record),
        "corpus proof differs from pinned data: {record}"
    );
}

fn hash(state: &mut u64, bytes: &[u8]) {
    for &byte in bytes {
        *state = (*state ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
}

fn keys<'a>(results: &'a [SimpleResult<'_>]) -> Vec<(u32, &'a str)> {
    let mut keys: Vec<_> = results
        .iter()
        .map(|r| (r.word_id, r.word.as_ref()))
        .collect();
    keys.sort_unstable();
    keys
}

pub fn validate(matcher: &SimpleMatcher, docs: &[&str]) -> Stats {
    let batch_exists = matcher.batch_is_match(docs);
    let batch_results = matcher.batch_process(docs);
    let batch_any = matcher.batch_find_match(docs);
    let batch_first = matcher.batch_find_first_match(docs);
    assert_eq!(batch_exists.len(), docs.len());
    assert_eq!(batch_results.len(), docs.len());
    assert_eq!(batch_any.len(), docs.len());
    assert_eq!(batch_first.len(), docs.len());
    #[cfg(feature = "parallel")]
    let (parallel_exists, parallel_results, parallel_any, parallel_first) = (
        matcher.par_batch_is_match(docs),
        matcher.par_batch_process(docs),
        matcher.par_batch_find_match(docs),
        matcher.par_batch_find_first_match(docs),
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
        let all = matcher.process(doc);
        let sorted = keys(&all);
        let exists = !all.is_empty();
        assert_eq!(matcher.is_match(doc), exists, "is_match at {i}");
        assert_eq!(batch_exists[i], exists, "batch_is_match at {i}");
        assert_eq!(keys(&batch_results[i]), sorted, "batch_process at {i}");
        assert_eq!(batch_any[i].is_some(), exists, "batch_find_match at {i}");
        if let Some(hit) = &batch_any[i] {
            assert!(all.contains(hit), "batch_find_match at {i}");
        }
        if let Some(hit) = matcher.find_match(doc) {
            assert!(all.contains(&hit), "find_match at {i}");
        } else {
            assert!(!exists, "find_match at {i}");
        }
        let first = matcher.find_first_match(doc);
        assert_eq!(batch_first[i], first, "batch_find_first_match at {i}");
        #[cfg(feature = "parallel")]
        {
            assert_eq!(parallel_exists[i], exists, "par_batch_is_match at {i}");
            assert_eq!(
                keys(&parallel_results[i]),
                sorted,
                "par_batch_process at {i}"
            );
            assert_eq!(
                parallel_any[i].is_some(),
                exists,
                "par_batch_find_match at {i}"
            );
            if let Some(hit) = &parallel_any[i] {
                assert!(all.contains(hit), "par_batch_find_match at {i}");
            }
            assert_eq!(
                parallel_first[i], first,
                "par_batch_find_first_match at {i}"
            );
        }
        assert_eq!(first.is_some(), exists, "find_first_match at {i}");
        hash(&mut stats.fingerprint, &(doc.len() as u64).to_le_bytes());
        hash(&mut stats.fingerprint, doc.as_bytes());
        hash(&mut stats.fingerprint, &(sorted.len() as u64).to_le_bytes());
        for &(id, word) in &sorted {
            hash(&mut stats.fingerprint, &id.to_le_bytes());
            hash(&mut stats.fingerprint, &(word.len() as u64).to_le_bytes());
            hash(&mut stats.fingerprint, word.as_bytes());
        }
        if let Some(hit) = first {
            assert!(all.contains(&hit.result), "first result at {i}");
            assert!(hit.start < hit.end && doc.get(hit.start..hit.end).is_some());
            hash(&mut stats.fingerprint, &hit.result.word_id.to_le_bytes());
            hash(&mut stats.fingerprint, &(hit.start as u64).to_le_bytes());
            hash(&mut stats.fingerprint, &(hit.end as u64).to_le_bytes());
        }
        reused.clear();
        matcher.process_into(doc, &mut reused);
        assert_eq!(keys(&reused), sorted, "process_into at {i}");
        stats.bytes += doc.len();
        stats.matching_docs += usize::from(exists);
        stats.hits += all.len();
    }
    stats
}
