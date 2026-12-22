#[path = "../batch/fixtures.rs"]
mod batch_fixtures;
#[path = "../common/build.rs"]
mod build;
#[path = "../corpus/fixtures.rs"]
mod corpus;
#[path = "../matrix/fixtures.rs"]
mod matrix;
#[path = "../corpus/pinned.rs"]
mod pinned;
#[path = "../corpus/proof.rs"]
mod proof;
#[path = "shapes.rs"]
mod shapes;
#[path = "../corpus/timing.rs"]
mod timing;

use std::{
    cell::Cell,
    hint::black_box,
    time::{Duration, Instant},
};

use matcher_rs::{Matcher, RuleKind};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Quick,
    #[default]
    Standard,
    Full,
}

#[path = "../common/dictionary.rs"]
mod dictionary;
use dictionary::Dictionary;

struct Runner {
    ran: Cell<bool>,
    tier: Tier,
    case: Option<String>,
    profile: Option<(String, Duration)>,
}
impl Runner {
    fn selected(&self, suite: &str, case: &str) -> bool {
        self.case
            .as_deref()
            .is_none_or(|name| match name.split_once('/') {
                Some((group, filter)) => group == suite && case == filter,
                None => {
                    name == case && !suite.starts_with("rotating-") && suite != "corpus-holdout"
                }
            })
    }
    #[inline(never)]
    fn run_queries(run: &mut dyn FnMut() -> usize, duration: Duration) {
        let start = Instant::now();
        while start.elapsed() < duration {
            for _ in 0..8 {
                black_box(run());
            }
        }
    }

    fn row(&self, suite: &str, case: &str, query: &str, proof: u64, samples: &[f64]) {
        let mut sorted = samples.to_vec();
        sorted.sort_unstable_by(f64::total_cmp);
        let median = sorted[sorted.len() / 2];
        println!("{suite}\t{case}\t{query}\t{median:.4}\t{proof:016x}\t{samples:?}");
        self.ran.set(true);
    }
    fn sample(iterations: usize, run: &mut dyn FnMut() -> usize) -> Duration {
        let start = Instant::now();
        for _ in 0..iterations {
            black_box(run());
        }
        start.elapsed()
    }

    fn bench_docs(
        &self,
        suite: &str,
        case: &str,
        query: &str,
        proof: u64,
        docs: usize,
        run: &mut dyn FnMut() -> usize,
    ) {
        if let Some((wanted, duration)) = &self.profile {
            if wanted == query {
                black_box(run());
                Self::run_queries(run, *duration);
                self.ran.set(true);
            }
            return;
        }
        let target = Duration::from_millis(match self.tier {
            Tier::Quick => 1,
            Tier::Standard => 6,
            Tier::Full => 12,
        });
        let mut iterations = 1;
        while Self::sample(iterations, run) < target && iterations < 1 << 24 {
            iterations *= 2;
        }
        let mut samples = [0.0; 5];
        for value in &mut samples {
            *value = Self::sample(iterations, run).as_secs_f64() * 1e9
                / (iterations as f64 * docs as f64);
        }
        self.row(suite, case, query, proof, &samples);
    }

    fn build_timed(&self, dict: Dictionary<'_>) -> (Matcher, [u128; 5]) {
        if let Some((query, duration)) = &self.profile {
            let m = dict.build();
            dict.verify(&m);
            if query == "build" {
                drop(m);
                let mut elapsed = Duration::ZERO;
                while elapsed < *duration {
                    let start = Instant::now();
                    let built = black_box(dict.build());
                    elapsed += start.elapsed();
                    drop(built);
                }
                self.ran.set(true);
                return (dict.build(), [0; 5]);
            }
            return (m, [0; 5]);
        }
        let (matcher, times) = build::measure(|| dict.build());
        dict.verify(&matcher);
        (matcher, times)
    }
    fn build_row(&self, suite: &str, case: &str, matcher: &Matcher, ns: [u128; 5], proof: u64) {
        if self.profile.is_none() {
            self.row(suite, case, "build", proof, &ns.map(|x| x as f64));
            self.row(
                suite,
                case,
                "heap_bytes",
                proof,
                &[matcher.heap_bytes() as f64],
            );
        }
    }
    fn validate(matcher: &Matcher, docs: &[&str]) -> u64 {
        assert!(!docs.is_empty());
        proof::validate(matcher, docs).fingerprint
    }

    fn serial(&self, suite: &str, case: &str, matcher: &Matcher, docs: &[&str], proof: u64) {
        let mut measure = |query: &str, run: &mut dyn FnMut() -> usize| {
            self.bench_docs(suite, case, query, proof, docs.len(), run);
        };
        timing::serial(&mut measure, matcher, docs);
    }

    fn batch(&self, suite: &str, case: &str, matcher: &Matcher, docs: &[&str], proof: u64) {
        let mut measure = |query: &str, run: &mut dyn FnMut() -> usize| {
            self.bench_docs(suite, case, query, proof, docs.len(), run);
        };
        timing::batch(&mut measure, matcher, docs);
        #[cfg(feature = "parallel")]
        timing::parallel_batch(&mut measure, matcher, docs);
    }

    fn coverage(&self) -> Tier {
        if self.case.is_some() {
            Tier::Full
        } else {
            self.tier
        }
    }

    fn includes(&self, suite: &str) -> bool {
        self.case
            .as_deref()
            .and_then(|name| name.split_once('/'))
            .is_none_or(|(group, _)| group == suite)
    }

    fn matrix_cases(&self) {
        const QUICK: &[&str] = &[
            "shared-anchor-hit",
            "tiny-hit",
            "tiny-miss",
            "ascii-long-early",
            "ascii-long-late",
            "ascii-long-miss",
            "normalize-short-hit",
            "normalize-long-ascii-lowercase-miss",
            "normalize-unicode-expanded-late",
            "late-veto",
            "boundary-repeats",
            "shared-prefix-mixed-long-late",
            "cjk-diverse-dense",
            "cjk-disjoint-dense",
            "saturation-dict-dense",
        ];
        for case in matrix::cases() {
            if !self.selected("matrix", case.name)
                || (self.coverage() == Tier::Quick && !QUICK.contains(&case.name))
            {
                continue;
            }
            let (matcher, ns) = self.build_timed(Dictionary {
                kind: RuleKind::Expression,
                rules: &case.rules,
            });
            matrix::verify(case.name, case.expected, &matcher, &case.text);
            let docs = [case.text.as_str()];
            let proof = Self::validate(&matcher, &docs);
            self.build_row("matrix", case.name, &matcher, ns, proof);
            self.serial("matrix", case.name, &matcher, &docs, proof);
        }
    }

    fn corpus_cases(&self) {
        let partitions: &[bool] = if self.coverage() == Tier::Full {
            &[false, true]
        } else {
            &[false]
        };
        for &holdout in partitions {
            let filters = if let Some(name) = &self.case {
                vec![name.rsplit('/').next().unwrap().to_owned()]
            } else if self.tier == Tier::Quick {
                [
                    "zh-short-literal-128",
                    "en-long-literal-1024",
                    "bank-compound",
                ]
                .map(str::to_owned)
                .to_vec()
            } else {
                Vec::new()
            };
            let corpus_options =
                corpus::Options::suite(holdout, self.coverage() == Tier::Full, filters);
            let suite = if holdout {
                "corpus-holdout"
            } else {
                "corpus-dev"
            };
            let rotating = format!("rotating-{}", corpus_options.partition);
            if let Some(name) = self.case.as_deref() {
                let case = name.rsplit('/').next().unwrap();
                if !self.selected(suite, case) && !self.selected(&rotating, case) {
                    continue;
                }
            }
            for case in corpus::cases(&corpus_options) {
                let dict = Dictionary {
                    kind: case.kind,
                    rules: &case.rules,
                };
                if case.name == "mixed-long-literal-8192" && self.selected(&rotating, case.name) {
                    self.rotate(&rotating, &case, dict, corpus_options.partition);
                }
                if !self.selected(suite, case.name) {
                    continue;
                }
                let (matcher, ns) = self.build_timed(dict);
                let docs: Vec<_> = case.documents.lines().collect();
                assert!(!docs.is_empty(), "empty corpus: {}", case.name);
                let stats = proof::validate(&matcher, &docs);
                let record =
                    pinned::record(corpus_options.partition, case.name, docs.len(), &stats);
                pinned::check(&record);
                let proof = stats.fingerprint;
                self.build_row(suite, case.name, &matcher, ns, proof);
                self.serial(suite, case.name, &matcher, &docs, proof);
                self.batch(suite, case.name, &matcher, &docs, proof);
            }
        }
    }

    fn batch_cases(&self) {
        let fixtures = batch_fixtures::Fixtures::new();
        for (name, matcher, text) in fixtures.cases() {
            if self.coverage() == Tier::Quick && !matches!(name, "short-hit" | "raw-direct-mixed") {
                continue;
            }
            let sizes: &[usize] = match self.coverage() {
                Tier::Quick => &[32],
                Tier::Standard => &[32, 512],
                Tier::Full => &batch_fixtures::SIZES,
            };
            for &size in sizes {
                if !self.selected("batch", &format!("{name}-{size}")) {
                    continue;
                }
                let docs = fixtures.texts(name, text, size);
                let proof = Self::validate(matcher, &docs);
                self.batch("batch", &format!("{name}-{size}"), matcher, &docs, proof);
            }
        }
    }

    fn rotate(&self, suite: &str, case: &corpus::Case, dict: Dictionary<'_>, partition: &str) {
        let docs: Vec<_> = case.documents.lines().collect();
        let matchers: Vec<_> = (0..8)
            .map(|_| {
                let m = dict.build();
                dict.verify(&m);
                m
            })
            .collect();
        let stats = proof::validate(&matchers[0], &docs);
        pinned::check(&pinned::record(partition, case.name, docs.len(), &stats));
        let mut ids = Vec::new();
        let mut hits = Vec::new();
        for query in ["match_ids_into", "find_all_into"] {
            let mut start = 0;
            self.bench_docs(
                suite,
                case.name,
                query,
                stats.fingerprint,
                docs.len(),
                &mut || {
                    start = (start + 1) % matchers.len();
                    let mut count = 0;
                    for (i, doc) in docs.iter().enumerate() {
                        let matcher = &matchers[(start + i) % matchers.len()];
                        if query == "match_ids_into" {
                            matcher.match_ids_into(black_box(doc), &mut ids);
                            count += black_box(&ids).len();
                        } else {
                            matcher.find_all_into(black_box(doc), &mut hits);
                            count += black_box(&hits).len();
                        }
                    }
                    count
                },
            );
        }
    }
}
pub fn run(tier: Tier, case: Option<String>, profile: Option<(String, Duration)>) {
    if profile.is_none() {
        println!("suite\tcase\tquery\tns\tproof\tsamples");
    }
    let runner = Runner {
        tier,
        case,
        profile,
        ran: Cell::new(false),
    };
    if runner.includes("matrix") {
        runner.matrix_cases();
    }
    runner.corpus_cases();
    if runner.includes("batch") {
        runner.batch_cases();
    }
    if runner.includes("literal-shape") {
        shapes::run(&runner);
    }
    assert!(
        runner.ran.get(),
        "unknown case or unsupported query for this tier"
    );
}
