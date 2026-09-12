//! Production-equivalent scan-engine characterization.
//!
//! Unlike the historical harness, this example calls the same engine wrappers
//! as `ScanPlan`: the low-level AC DFA driver and the production charwise DAAC
//! driver.
//!
//! ```sh
//! cargo run --profile bench --example characterize_engines \
//!   -p matcher_rs --features _engine_characterization > dispatch.csv
//! ```
//!
//! Comma-separated environment overrides:
//! - `ENGINES=ac_dfa,daac_bytewise,`
//!   `daac_bytewise_no_prefilter,daac_charwise,daac_charwise_no_prefilter`
//! - `MODES=materialized,streaming,is_match`
//! - `SIZES=...`, `PAT_CJK=...`, `TEXT_CJK=...`
//! - `SCENARIOS=miss,sparse,dense,early`
//! - `SOG=eligible,ineligible`
//! - `ITERS=...`, `BUILD_ITERS=...`, `TEXT_BYTES=...`, `SAMPLE_MS=...`

use std::{collections::HashSet, env, hint::black_box, str::FromStr, time::Instant};

use matcher_rs::engine_characterization::{CharacterizationEngine, CharacterizationEngineKind};

const EN_WORD_LIST: &str = include_str!("../../data/word/en/dictionary.txt");
const CN_WORD_LIST: &str = include_str!("../../data/word/cn/jieba.txt");
const ASCII_HIT_PATTERN: &str = "matcherbenchmarkneedle";
const CJK_HIT_PATTERN: &str = "性能基准测试";
const ASCII_FILLER: char = '\u{1}';
const THREE_BYTE_FILLER: char = '\u{e000}';

#[derive(Clone, Copy, Debug)]
enum ScanMode {
    Materialized,
    Streaming,
    IsMatch,
}

impl ScanMode {
    const fn name(self) -> &'static str {
        match self {
            Self::Materialized => "materialized",
            Self::Streaming => "streaming",
            Self::IsMatch => "is_match",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        match name {
            "materialized" | "search" => Some(Self::Materialized),
            "streaming" => Some(Self::Streaming),
            "is_match" => Some(Self::IsMatch),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum MatchScenario {
    Miss,
    Sparse,
    Dense,
    Early,
}

impl MatchScenario {
    const fn name(self) -> &'static str {
        match self {
            Self::Miss => "miss",
            Self::Sparse => "sparse",
            Self::Dense => "dense",
            Self::Early => "early",
        }
    }

    const fn first_hit_at(self) -> Option<usize> {
        match self {
            Self::Miss => None,
            Self::Sparse => Some(64 * 1024),
            Self::Dense => Some(64),
            Self::Early => Some(0),
        }
    }

    const fn hit_interval(self) -> usize {
        match self {
            Self::Miss | Self::Early => usize::MAX,
            Self::Sparse => 64 * 1024,
            Self::Dense => 256,
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        match name {
            "miss" => Some(Self::Miss),
            "sparse" => Some(Self::Sparse),
            "dense" => Some(Self::Dense),
            "early" => Some(Self::Early),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum SogEligibility {
    Eligible,
    Ineligible,
}

impl SogEligibility {
    const fn name(self) -> &'static str {
        match self {
            Self::Eligible => "eligible",
            Self::Ineligible => "ineligible",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        match name {
            "eligible" => Some(Self::Eligible),
            "ineligible" => Some(Self::Ineligible),
            _ => None,
        }
    }
}

fn parse_list_env<T>(key: &str, defaults: &[T]) -> Vec<T>
where
    T: FromStr + Clone,
{
    env::var(key).map_or_else(
        |_| defaults.to_vec(),
        |value| {
            value
                .split(',')
                .filter_map(|item| item.trim().parse().ok())
                .collect()
        },
    )
}

fn parse_named_env<T: Copy>(
    key: &str,
    defaults: &[T],
    parse: impl Fn(&str) -> Option<T>,
) -> Vec<T> {
    env::var(key).map_or_else(
        |_| defaults.to_vec(),
        |value| {
            value
                .split(',')
                .filter_map(|item| parse(item.trim()))
                .collect()
        },
    )
}

fn sample_words(source: &str, n: usize, ascii_only: bool) -> Vec<String> {
    let mut words: Vec<&str> = source
        .lines()
        .filter(|word| !word.is_empty() && word.len() >= 2)
        .collect();
    words.sort_unstable();
    words.dedup();
    if ascii_only {
        words.retain(|word| word.is_ascii());
    } else {
        words.retain(|word| !word.is_ascii());
    }

    let n = n.min(words.len());
    let mut sampled = Vec::with_capacity(n);
    let mut seen = HashSet::new();
    for i in 0.. {
        if sampled.len() >= n {
            break;
        }
        let index = (i * 997) % words.len();
        if seen.insert(index) {
            sampled.push(words[index].to_owned());
        }
    }
    sampled
}

fn patterns_with_cjk_pct(n: usize, cjk_pct: u8, sog: SogEligibility) -> Vec<String> {
    let mandatory = match sog {
        SogEligibility::Eligible => 2,
        SogEligibility::Ineligible => 3,
    };
    let sampled_count = n.saturating_sub(mandatory);
    let cjk_count = (sampled_count as f64 * f64::from(cjk_pct) / 100.0).round() as usize;
    let mut patterns = sample_words(EN_WORD_LIST, sampled_count - cjk_count, true);
    patterns.extend(sample_words(CN_WORD_LIST, cjk_count, false));
    patterns.push(ASCII_HIT_PATTERN.to_owned());
    patterns.push(CJK_HIT_PATTERN.to_owned());
    if matches!(sog, SogEligibility::Ineligible) {
        // A one-byte pattern makes DAAC's v5 SOG builder return `None`.
        patterns.push("#".to_owned());
    }
    patterns
}

fn synthetic_text(cjk_pct: u8, target_bytes: usize, scenario: MatchScenario) -> String {
    let mut text = String::with_capacity(target_bytes + 64);
    let mut char_index = 0usize;
    let mut next_hit = scenario.first_hit_at();

    while text.len() < target_bytes {
        if next_hit.is_some_and(|position| text.len() >= position) {
            text.push_str(ASCII_HIT_PATTERN);
            text.push_str(CJK_HIT_PATTERN);
            next_hit = match scenario.hit_interval() {
                usize::MAX => None,
                interval => Some(text.len().saturating_add(interval)),
            };
            continue;
        }

        if cjk_pct > 0 && char_index % 100 < usize::from(cjk_pct) {
            // Private-use filler is absent from the repository dictionaries
            // while retaining the three-byte UTF-8 shape of common CJK text.
            text.push(THREE_BYTE_FILLER);
        } else {
            // Control filler is absent from the repository dictionaries and
            // prevents a nominal miss case from accidentally matching "xx".
            text.push(ASCII_FILLER);
        }
        char_index += 1;
    }
    text
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|left, right| left.partial_cmp(right).unwrap());
    values[values.len() / 2]
}

fn build_engine(
    kind: CharacterizationEngineKind,
    patterns: &[String],
    build_iters: usize,
) -> Result<(CharacterizationEngine, f64), String> {
    let mut times = Vec::with_capacity(build_iters);
    let mut last = None;
    for _ in 0..build_iters {
        let start = Instant::now();
        let engine = CharacterizationEngine::build(kind, patterns)?;
        times.push(start.elapsed().as_secs_f64());
        last = Some(engine);
    }
    Ok((last.unwrap(), median(&mut times)))
}

fn run_mode(engine: &CharacterizationEngine, mode: ScanMode, text: &str) -> usize {
    match mode {
        ScanMode::Materialized => engine.count_materialized(text),
        ScanMode::Streaming => engine.count_streaming(text),
        ScanMode::IsMatch => usize::from(engine.is_match(text)),
    }
}

fn measure(
    engine: &CharacterizationEngine,
    mode: ScanMode,
    text: &str,
    iters: usize,
    target_sample_seconds: f64,
) -> (f64, usize, usize) {
    const MAX_CALLS_PER_SAMPLE: usize = 100_000;

    let probe_start = Instant::now();
    let mut result = black_box(run_mode(engine, mode, text));
    let probe_seconds = probe_start.elapsed().as_secs_f64().max(f64::EPSILON);
    let calls_per_sample = (target_sample_seconds / probe_seconds)
        .ceil()
        .clamp(1.0, MAX_CALLS_PER_SAMPLE as f64) as usize;

    let mut times = Vec::with_capacity(iters);
    for _ in 0..iters {
        let start = Instant::now();
        for _ in 0..calls_per_sample {
            result = black_box(run_mode(engine, mode, text));
        }
        times.push(start.elapsed().as_secs_f64() / calls_per_sample as f64);
    }
    (median(&mut times), result, calls_per_sample)
}

fn main() {
    let engines = parse_named_env(
        "ENGINES",
        &[
            CharacterizationEngineKind::AcDfa,
            CharacterizationEngineKind::DaacBytewise,
            CharacterizationEngineKind::DaacCharwise,
        ],
        CharacterizationEngineKind::from_name,
    );
    let modes = parse_named_env(
        "MODES",
        &[
            ScanMode::Materialized,
            ScanMode::Streaming,
            ScanMode::IsMatch,
        ],
        ScanMode::from_name,
    );
    let scenarios = parse_named_env(
        "SCENARIOS",
        &[
            MatchScenario::Miss,
            MatchScenario::Sparse,
            MatchScenario::Dense,
        ],
        MatchScenario::from_name,
    );
    let sog_eligibilities = parse_named_env(
        "SOG",
        &[SogEligibility::Eligible, SogEligibility::Ineligible],
        SogEligibility::from_name,
    );
    let sizes: Vec<usize> = parse_list_env(
        "SIZES",
        &[
            10, 50, 100, 500, 1_000, 2_000, 5_000, 10_000, 20_000, 50_000,
        ],
    );
    let pattern_cjk: Vec<u8> = parse_list_env("PAT_CJK", &[0, 25, 50, 75, 100]);
    let text_cjk: Vec<u8> = parse_list_env("TEXT_CJK", &[0, 10, 20, 30, 40, 50, 60, 80, 100]);
    let iters = env::var("ITERS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(5);
    let build_iters = env::var("BUILD_ITERS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3);
    let text_bytes = env::var("TEXT_BYTES")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(200_000);
    let sample_ms = env::var("SAMPLE_MS")
        .ok()
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(1.0);

    let total = engines.len()
        * sizes.len()
        * pattern_cjk.len()
        * sog_eligibilities.len()
        * modes.len()
        * scenarios.len()
        * text_cjk.len();
    let mut done = 0usize;
    eprintln!(
        "characterize_engines: {total} measurements, {iters} search iterations, {build_iters} build iterations, {sample_ms} ms samples"
    );
    println!(
        "engine,mode,n,pat_cjk,text_cjk,char_density,scenario,sog_eligibility,dfa_prefilter,build_us,heap_bytes,median_us,throughput_mbps,text_bytes,matches,calls_per_sample"
    );

    for &kind in &engines {
        for &size in &sizes {
            for &pat_cjk in &pattern_cjk {
                for &sog in &sog_eligibilities {
                    let patterns = patterns_with_cjk_pct(size, pat_cjk, sog);
                    let (engine, build_seconds) = build_engine(kind, &patterns, build_iters)
                        .unwrap_or_else(|error| panic!("failed to build {}: {error}", kind.name()));
                    let heap_bytes = engine.heap_bytes();
                    let dfa_prefilter = engine.has_dfa_prefilter();

                    for &mode in &modes {
                        for &scenario in &scenarios {
                            for &text_mix in &text_cjk {
                                let text = synthetic_text(text_mix, text_bytes, scenario);
                                let density = bytecount::num_chars(text.as_bytes()) as f64
                                    / text.len() as f64;
                                let (median_seconds, matches, calls_per_sample) =
                                    measure(&engine, mode, &text, iters, sample_ms / 1_000.0);
                                let throughput =
                                    text.len() as f64 / (1024.0 * 1024.0) / median_seconds;
                                done += 1;

                                println!(
                                    "{},{},{},{},{},{:.6},{},{},{},{:.2},{},{:.6},{:.2},{},{},{}",
                                    kind.name(),
                                    mode.name(),
                                    patterns.len(),
                                    pat_cjk,
                                    text_mix,
                                    density,
                                    scenario.name(),
                                    sog.name(),
                                    dfa_prefilter,
                                    build_seconds * 1_000_000.0,
                                    heap_bytes,
                                    median_seconds * 1_000_000.0,
                                    throughput,
                                    text.len(),
                                    matches,
                                    calls_per_sample,
                                );
                                eprint!(
                                    "\r[{done}/{total}] {} {} n={} p{}_t{} {} {}: {:.0} MB/s    ",
                                    kind.name(),
                                    mode.name(),
                                    patterns.len(),
                                    pat_cjk,
                                    text_mix,
                                    scenario.name(),
                                    sog.name(),
                                    throughput,
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!("\ndone.");
}
