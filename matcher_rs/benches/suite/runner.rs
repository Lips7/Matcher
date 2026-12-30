#[path = "../batch/fixtures.rs"]
mod batch_fixtures;
#[path = "../common/build.rs"]
mod build;
#[path = "../corpus/fixtures.rs"]
pub(crate) mod corpus;
#[path = "decisions.rs"]
mod decisions;
#[path = "../common/dictionary.rs"]
pub(crate) mod dictionary;
#[path = "evidence.rs"]
mod evidence;
#[path = "../matrix/fixtures.rs"]
mod matrix;
#[path = "../corpus/pinned.rs"]
mod pinned;
#[path = "../corpus/proof.rs"]
pub(crate) mod proof;
#[path = "shapes.rs"]
mod shapes;
#[path = "stream.rs"]
mod stream;
#[path = "../corpus/timing.rs"]
mod timing;
#[path = "varied.rs"]
mod varied;
#[path = "workloads.rs"]
mod workloads;

use std::{
    cell::Cell,
    hint::black_box,
    time::{Duration, Instant},
};

use dictionary::Dictionary;
use matcher_rs::{Matcher, RuleKind};
pub use timing::Query;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Quick,
    #[default]
    Standard,
    Full,
}

pub(crate) fn measure(
    tier: Tier,
    sample_ms: Option<u64>,
    docs: usize,
    run: &mut dyn FnMut() -> usize,
) -> [f64; 5] {
    fn sample(iterations: usize, run: &mut dyn FnMut() -> usize) -> Duration {
        let start = Instant::now();
        for _ in 0..iterations {
            black_box(run());
        }
        start.elapsed()
    }

    let target = Duration::from_millis(sample_ms.unwrap_or(match tier {
        Tier::Quick => 1,
        Tier::Standard => 6,
        Tier::Full => 12,
    }));
    let mut iterations = 1;
    while sample(iterations, run) < target && iterations < 1 << 24 {
        iterations *= 2;
    }
    let mut samples = [0.0; 5];
    for value in &mut samples {
        *value = sample(iterations, run).as_secs_f64() * 1e9 / (iterations as f64 * docs as f64);
    }
    samples
}

#[derive(Default)]
pub struct Focus {
    pub suite: Option<String>,
    pub filters: Vec<String>,
    pub large: bool,
    pub custom: bool,
    pub verify: bool,
    pub fixed_work: bool,
}

// Callgrind toggles collection around the inner function and dumps after
// the outer one. One dump per printed row, with no calibration or clock.
#[inline(never)]
fn count_unit<T>(run: impl FnOnce() -> T) -> T {
    black_box(run())
}

#[inline(never)]
fn trace_unit<T>(run: impl FnOnce() -> T) -> T {
    black_box(count_unit(run))
}

pub trait Profiler {
    fn verified(&self, _units: usize, _proof: u64) {}
    fn query(&self, run: &mut Query<'_>);
    fn build(&self, build: &dyn Fn() -> Matcher) -> Matcher;
}

struct Runner<'a> {
    focus: Focus,
    query: Option<String>,
    sample_ms: Option<u64>,
    ran: Cell<bool>,
    tier: Tier,
    case: Option<String>,
    profile: Option<(String, &'a dyn Profiler)>,
}
impl Runner<'_> {
    fn selected(&self, suite: &str, case: &str) -> bool {
        self.includes(suite)
            && (self.focus.filters.is_empty()
                || self.focus.filters.iter().any(|f| case.contains(f)))
            && self
                .case
                .as_deref()
                .is_none_or(|name| match name.split_once('/') {
                    Some((group, filter)) => group == suite && case == filter,
                    None => {
                        name == case
                            && !suite.starts_with("rotating-")
                            && !suite.starts_with("distinct-")
                            && suite != "corpus-holdout"
                    }
                })
    }
    fn row(&self, suite: &str, case: &str, query: &str, proof: u64, samples: [f64; 5]) {
        let mut sorted = samples;
        sorted.sort_unstable_by(f64::total_cmp);
        let median = sorted[sorted.len() / 2];
        println!("{suite}\t{case}\t{query}\t{median:.4}\t{proof:016x}\t{samples:?}");
        self.ran.set(true);
    }
    fn wants(&self, query: &str) -> bool {
        self.query.as_deref().is_none_or(|wanted| wanted == query)
    }
    fn bench_docs(
        &self,
        suite: &str,
        case: &str,
        query: &str,
        proof: u64,
        docs: usize,
        run: &mut Query<'_>,
    ) {
        if !self.wants(query) {
            return;
        }
        if let Some((wanted, profiler)) = &self.profile {
            if wanted == query {
                profiler.query(run);
                profiler.verified(docs, proof);
                self.ran.set(true);
            }
            return;
        }
        if self.focus.fixed_work {
            let expected = black_box(run());
            assert_eq!(trace_unit(run), expected);
            println!("{suite}\t{case}\t{query}\t{docs}\t{proof:016x}");
            self.ran.set(true);
            return;
        }
        let samples = measure(self.tier, self.sample_ms, docs, run);
        self.row(suite, case, query, proof, samples);
    }

    fn build_timed(&self, dict: Dictionary<'_>) -> (Matcher, [u128; 5], u64) {
        let (matcher, times) = match &self.profile {
            _ if self.focus.verify || !self.wants("build") => (dict.build(), [0; 5]),
            Some((query, profiler)) if query == "build" => {
                self.ran.set(true);
                (profiler.build(&|| dict.build()), [0; 5])
            }
            Some(_) => (dict.build(), [0; 5]),
            None if self.focus.fixed_work => (trace_unit(|| dict.build()), [0; 5]),
            None => build::measure(|| dict.build()),
        };
        let digest = dict.verify(&matcher);
        (matcher, times, digest)
    }
    fn build_row(&self, suite: &str, case: &str, ns: [u128; 5], proof: u64) {
        if let Some((query, profiler)) = &self.profile {
            if query == "build" {
                profiler.verified(1, proof);
            }
        } else if self.wants("build") {
            if self.focus.fixed_work {
                println!("{suite}\t{case}\tbuild\t1\t{proof:016x}");
                self.ran.set(true);
            } else {
                self.row(suite, case, "build", proof, ns.map(|x| x as f64));
            }
        }
    }
    fn validate(matcher: &Matcher, docs: &[&str], digest: u64) -> u64 {
        assert!(!docs.is_empty());
        proof::validate(matcher, docs).comparison(digest)
    }

    fn serial(&self, suite: &str, case: &str, matcher: &Matcher, docs: &[&str], proof: u64) {
        let mut measure = |query: &str, run: &mut Query<'_>| {
            self.bench_docs(suite, case, query, proof, docs.len(), run);
        };
        timing::serial(&mut measure, matcher, docs);
    }

    fn batch(&self, suite: &str, case: &str, matcher: &Matcher, docs: &[&str], proof: u64) {
        let mut measure = |query: &str, run: &mut Query<'_>| {
            self.bench_docs(suite, case, query, proof, docs.len(), run);
        };
        if let Some((selector, _)) = &self.profile
            && selector.contains('@')
        {
            return stream::profile(&mut measure, matcher, docs, selector);
        }
        timing::batch(&mut measure, matcher, docs);
    }

    fn coverage(&self) -> Tier {
        if self.case.is_some() {
            Tier::Full
        } else {
            self.tier
        }
    }

    fn group(&self) -> Option<&str> {
        self.focus.suite.as_deref().or_else(|| {
            let (suite, _) = self.case.as_deref()?.split_once('/')?;
            Some(suite)
        })
    }

    fn includes(&self, suite: &str) -> bool {
        self.group().is_none_or(|group| group == suite)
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
            let (matcher, ns, digest) = self.build_timed(Dictionary {
                kind: RuleKind::Expression,
                rules: &case.rules,
            });
            matrix::verify(case.name, case.expected, &matcher, &case.text);
            let docs = [case.text.as_str()];
            let proof = Self::validate(&matcher, &docs, digest);
            self.build_row("matrix", case.name, ns, proof);
            self.serial("matrix", case.name, &matcher, &docs, proof);
        }
    }

    fn corpus_cases(&self) {
        let partitions: &[bool] = if self.focus.suite.as_deref() == Some("corpus-holdout") {
            &[true]
        } else if self.coverage() == Tier::Full {
            &[false, true]
        } else {
            &[false]
        };
        for &holdout in partitions {
            let filters = if self.focus.suite.is_some() {
                self.focus.filters.clone()
            } else if let Some(name) = &self.case {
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
            let corpus_options = corpus::Options::suite(
                holdout,
                self.focus.large || self.coverage() == Tier::Full,
                filters,
            );
            let suite = if holdout {
                "corpus-holdout"
            } else {
                "corpus-dev"
            };
            let rotating = format!("rotating-{}", corpus_options.partition);
            let distinct = format!("distinct-{}", corpus_options.partition);
            if !self.includes(suite) && !self.includes(&rotating) && !self.includes(&distinct) {
                continue;
            }
            if let Some(name) = self.case.as_deref() {
                let case = name.rsplit('/').next().unwrap();
                if !self.selected(suite, case)
                    && !self.selected(&rotating, case)
                    && !self.selected(&distinct, case)
                {
                    continue;
                }
            }
            for case in corpus::cases(&corpus_options) {
                let dict = Dictionary {
                    kind: case.kind,
                    rules: &case.rules,
                };
                if case.name == "mixed-long-literal-8192" {
                    for (name, diverse) in [(&rotating, false), (&distinct, true)] {
                        if self.selected(name, case.name) {
                            self.rotate(name, &case, corpus_options.partition, diverse);
                        }
                    }
                }
                if !self.selected(suite, case.name) {
                    continue;
                }
                let (matcher, ns, digest) = self.build_timed(dict);
                let docs: Vec<_> = case.documents.lines().collect();
                assert!(!docs.is_empty(), "empty corpus: {}", case.name);
                let stats = proof::validate(&matcher, &docs);
                let record = pinned::record(
                    corpus_options.partition,
                    case.name,
                    docs.len(),
                    &stats,
                    digest,
                );
                if !self.focus.custom {
                    pinned::check(&record);
                }
                if self.focus.verify {
                    println!("{record}");
                    self.ran.set(true);
                    continue;
                }
                let proof = stats.comparison(digest);
                self.build_row(suite, case.name, ns, proof);
                self.serial(suite, case.name, &matcher, &docs, proof);
                self.batch(suite, case.name, &matcher, &docs, proof);
            }
        }
    }

    fn batch_cases(&self) {
        let fixtures = batch_fixtures::Fixtures::new();
        for (name, (matcher, digest), text) in fixtures.cases() {
            if self.coverage() == Tier::Quick && !matches!(name, "short-hit" | "raw-direct-mixed") {
                continue;
            }
            let sizes: &[usize] = match self.coverage() {
                Tier::Quick => &[32],
                Tier::Standard => &[32, 512],
                Tier::Full if name.ends_with("-varied") => &[7, 8, 9, 32, 128, 512, 2048],
                Tier::Full => &batch_fixtures::SIZES,
            };
            for &size in sizes {
                if !self.selected("batch", &format!("{name}-{size}")) {
                    continue;
                }
                let docs = fixtures.texts(name, text, size);
                let proof = Self::validate(matcher, &docs, *digest);
                self.batch("batch", &format!("{name}-{size}"), matcher, &docs, proof);
            }
        }
    }

    fn rotate(&self, suite: &str, case: &corpus::Case, partition: &str, distinct: bool) {
        let docs: Vec<_> = case.documents.lines().collect();
        let mut matchers = Vec::with_capacity(8);
        let mut fingerprint = 0_u64;
        for offset in 0..8 {
            // Each distinct dictionary omits a different eighth of the real terms.
            let subset;
            let rules = if distinct {
                subset = case
                    .rules
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| i % 8 != offset)
                    .map(|(_, rule)| rule.clone())
                    .collect::<Vec<_>>();
                &subset
            } else {
                &case.rules
            };
            let dict = Dictionary {
                kind: case.kind,
                rules,
            };
            let matcher = dict.build();
            let digest = dict.verify(&matcher);
            let stats = proof::validate(&matcher, &docs);
            if !distinct {
                pinned::check(&pinned::record(
                    partition,
                    case.name,
                    docs.len(),
                    &stats,
                    digest,
                ));
            }
            fingerprint = fingerprint
                .rotate_left(7)
                .wrapping_add(stats.comparison(digest));
            matchers.push(matcher);
        }
        fn schedule(
            matchers: &[Matcher],
            docs: &[&str],
            mut query: impl FnMut(&Matcher, &str) -> usize,
        ) -> usize {
            let mut count = 0;
            for start in 0..matchers.len() {
                for (i, doc) in docs.iter().enumerate() {
                    let matcher = &matchers[(start + i) % matchers.len()];
                    count += query(matcher, black_box(*doc));
                }
            }
            count
        }

        let mut ids = Vec::new();
        let mut hits = Vec::new();
        macro_rules! bench {
            ($name:literal, $query:expr) => {
                self.bench_docs(
                    suite,
                    case.name,
                    $name,
                    fingerprint,
                    docs.len() * matchers.len(),
                    &mut || schedule(&matchers, &docs, $query),
                );
            };
        }
        bench!("is_match", |m, doc| usize::from(black_box(m.is_match(doc))));
        bench!("find_any", |m, doc| usize::from(
            black_box(m.find_any(doc)).is_some()
        ));
        bench!("find", |m, doc| usize::from(
            black_box(m.find(doc)).is_some()
        ));
        bench!("match_ids_into", |m, doc| {
            m.match_ids_into(doc, &mut ids);
            black_box(&ids).len()
        });
        bench!("find_all_into", |m, doc| {
            m.find_all_into(doc, &mut hits);
            black_box(&hits).len()
        });
    }
}
pub fn run(
    tier: Tier,
    case: Option<String>,
    profile: Option<(String, &dyn Profiler)>,
    focus: Focus,
) {
    if focus.verify {
        println!("split\tcase\tdocs\tbytes\tmatching_docs\thits\tproof\tdictionary");
    } else if focus.fixed_work {
        println!("suite\tcase\tquery\tunits\tproof");
    } else if profile.is_none() {
        println!("suite\tcase\tquery\tns\tproof\tsamples");
    }
    // Profiling and verification keep their existing behavior regardless of
    // benchmark-only environment settings.
    let (query, sample_ms) = if focus.verify || profile.is_some() {
        (None, None)
    } else {
        let query = match std::env::var("MATCHER_BENCH_QUERY") {
            Ok(value) => Some(value),
            Err(std::env::VarError::NotPresent) => None,
            Err(error) => panic!("invalid MATCHER_BENCH_QUERY: {error}"),
        };
        if let Some(ref query) = query {
            assert!(
                !query.is_empty() && query.trim() == query,
                "invalid MATCHER_BENCH_QUERY"
            );
        }
        let sample_ms = match std::env::var("MATCHER_BENCH_SAMPLE_MS") {
            Ok(value) => Some(
                value
                    .parse::<u64>()
                    .ok()
                    .filter(|&ms| ms > 0)
                    .expect("MATCHER_BENCH_SAMPLE_MS must be a positive integer"),
            ),
            Err(std::env::VarError::NotPresent) => None,
            Err(error) => panic!("invalid MATCHER_BENCH_SAMPLE_MS: {error}"),
        };
        (query, sample_ms)
    };
    let runner = Runner {
        focus,
        query,
        sample_ms,
        tier,
        case,
        profile,
        ran: Cell::new(false),
    };
    // Generated workloads require an explicit focus or qualified case at every tier.
    if let Some(suite @ ("evidence" | "evidence-holdout")) = runner.group() {
        evidence::run(&runner, suite);
    }
    if let Some(suite @ ("varied" | "varied-holdout")) = runner.group() {
        varied::run(&runner, suite);
    }
    if runner.includes("matrix") {
        runner.matrix_cases();
    }
    runner.corpus_cases();
    if runner.includes("mixed-rules") {
        workloads::run(&runner);
    }
    if runner.includes("batch") {
        runner.batch_cases();
    }
    if runner.includes("decisions") {
        decisions::run(&runner);
    }
    if runner.includes("literal-shape") {
        shapes::run(&runner);
    }
    assert!(
        runner.ran.get(),
        "unknown case or unsupported query for this tier (check MATCHER_BENCH_QUERY)"
    );
}
