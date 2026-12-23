use super::proof::Stats;

pub fn record(split: &str, name: &str, docs: usize, stats: &Stats, dictionary: u64) -> String {
    format!(
        "{split}\t{name}\t{docs}\t{}\t{}\t{}\t{:016x}\t{dictionary:016x}",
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
