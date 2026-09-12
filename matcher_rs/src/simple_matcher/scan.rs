//! Scan-engine compilation and match iteration for [`super::SimpleMatcher`].
//!
//! This module owns the Aho-Corasick automata that power Pass 1 (pattern scan)
//! of the two-pass matching pipeline. Two independent engines are compiled:
//!
//! - **Bytewise engine** ([`BytewiseMatcher`]) — scans byte-by-byte over the
//!   full pattern set. With the `dfa` feature enabled, this builds an
//!   `aho-corasick` `dfa::DFA` and uses its low-level `Automaton` API for
//!   maximum throughput. When no Teddy SIMD prefilter is active (>100
//!   patterns), both materialized and fused streaming paths use a custom
//!   `next_state` loop, eliminating iterator overhead and enabling DFA use on
//!   the fused path. When a prefilter is active, `try_find_overlapping` is used
//!   instead so Teddy can skip non-matching regions. Without `dfa`, falls back
//!   to `daachorse`'s bytewise double-array Aho-Corasick.
//!
//! - **Charwise engine** ([`CharwiseMatcher`]) — scans character-wise using
//!   `daachorse`'s charwise automaton. Also built over the **full** pattern
//!   set. CJK characters are 3 UTF-8 bytes, so charwise does 1 state transition
//!   vs 3 for bytewise — ~1.6–1.9× faster on CJK-heavy text.
//!
//! The [`ScanPlan`] struct bundles both engines together with the
//! [`PatternIndex`] that maps raw automaton values back to rule metadata.
//!
//! # Engine dispatch call graph
//!
//! ```text
//! ScanPlan::for_each_match_value(text, density, on_hit)
//! └── dispatch!(density)
//!     ├── density ≥ 0.55 → BytewiseMatcher
//!     │   ├── [dfa + prefilter]   DFA try_find_overlapping (Teddy SIMD skip)
//!     │   ├── [dfa, no prefilter] BytewiseDFAEngine::scan() (next_state loop)
//!     │   └── [no dfa]            DAAC find_overlapping_iter
//!     └── density < 0.55 → CharwiseMatcher
//!         └── DAAC charwise find_overlapping_iter
//!
//! ScanPlan::for_each_match_value_from_iter(iter, density, on_hit)
//! └── dispatch!(density)
//!     ├── BytewiseMatcher  → DFAEngine::scan_from_iter() (or DAAC without DFA)
//!     └── CharwiseMatcher  → DAAC charwise from_iter
//!
//! ScanPlan::is_match(text)       ← fast path, no callbacks
//! └── dispatch! → is_match()
//! ```
//!
//! # Engine selection
//!
//! [`ScanPlan::is_match`] and [`ScanPlan::for_each_match_value`] use a SIMD
//! character density scan ([`text_char_density`]) to select the engine. When
//! the character density (chars/bytes) is ≥ [`CHARWISE_DENSITY_THRESHOLD`]
//! (0.55, ~40% CJK characters) the bytewise engine is used; below the
//! threshold the charwise engine is selected.

use std::borrow::Cow;

#[cfg(feature = "dfa")]
use aho_corasick::{
    Anchored, Input, MatchKind as AcMatchKind,
    automaton::{Automaton as _, OverlappingState},
    dfa::{Builder as AcDfaBuilder, DFA as AcDfa},
};
use daachorse::{
    CharwiseDoubleArrayAhoCorasick as CharwiseDAACEngine,
    CharwiseDoubleArrayAhoCorasickBuilder as CharwiseDAACBuilder, MatchKind as DAACMatchKind,
};
#[cfg(any(not(feature = "dfa"), feature = "_engine_characterization"))]
use daachorse::{
    DoubleArrayAhoCorasick as BytewiseDAACEngine,
    DoubleArrayAhoCorasickBuilder as BytewiseDAACBuilder,
};

use super::{
    error::MatcherError,
    pattern::{PatternEntry, PatternIndex},
    rule::RuleInfo,
};

/// Character density threshold for switching from bytewise to charwise engine.
///
/// The historical 8,932-point calibration placed the crossover near 40% CJK:
/// `1 / (0.4×3 + 0.6×1) ≈ 0.556`. A production-equivalent daachorse 5.0
/// recalibration found that hit density and prefilter eligibility now dominate
/// the crossover: no replacement single or per-route threshold met the
/// regression guardrail across miss, sparse-hit, and dense-hit scenarios.
/// Retain 0.55 as the compatibility default until a representative production
/// workload can supply weights for those conflicting cases.
pub(super) const CHARWISE_DENSITY_THRESHOLD: f32 = 0.55;

/// Try Teddy only for small dictionaries. The upstream builder still decides
/// whether the patterns are selective enough to construct a prefilter.
#[cfg(feature = "dfa")]
const TEDDY_PREFILTER_MAX_PATTERNS: usize = 100;

/// Computes character density (codepoints / bytes) using SIMD via `bytecount`.
///
/// Returns a value in `(0.0, 1.0]` for non-empty text: 1.0 = pure ASCII,
/// lower values indicate more multi-byte characters (e.g. 0.33 for pure
/// 3-byte CJK). Returns 1.0 for empty text.
#[inline(always)]
pub(super) fn text_char_density(text: &str) -> f32 {
    let bytes = text.as_bytes();
    let len = bytes.len();
    if len == 0 {
        return 1.0;
    }
    bytecount::num_chars(bytes) as f32 / len as f32
}

// ── Unified scan trait ──────────────────────────────────────────────────

/// Common query interface implemented by both bytewise and charwise engines.
trait ScanEngine {
    /// Returns whether any compiled pattern matches `text`.
    fn is_match(&self, text: &str) -> bool;

    /// Calls `on_value(raw_value, start, end)` for each overlapping match in
    /// `text`. Returns `true` on early exit.
    fn for_each_match_value(
        &self,
        text: &str,
        on_value: impl FnMut(u32, usize, usize) -> bool,
    ) -> bool;

    /// Streaming variant of
    /// [`for_each_match_value`](Self::for_each_match_value) from a byte
    /// iterator. With `dfa` and no prefilter, uses the DFA's `next_state` loop
    /// directly. Otherwise falls back to DAAC.
    fn for_each_match_value_from_iter(
        &self,
        iter: impl Iterator<Item = u8>,
        on_value: impl FnMut(u32, usize, usize) -> bool,
    ) -> bool;

    /// Returns the estimated heap memory in bytes owned by this engine.
    fn heap_bytes(&self) -> usize;
}

// ── Bytewise DFA engine ─────────────────────────────────────────────────

/// DFA component of the bytewise scan engine.
///
/// Owns the `aho-corasick` DFA and its value map. Accessed via the low-level
/// `Automaton` API (`next_state`, `is_special`, `is_match`, etc.) for maximum
/// throughput. All DFA logic lives here; `BytewiseMatcher` delegates to it.
#[cfg(feature = "dfa")]
#[derive(Clone)]
struct BytewiseDFAEngine {
    dfa: AcDfa,
    /// Maps DFA pattern index → raw match value (bridges `aho-corasick` pattern
    /// ids to our encoding).
    dfa_to_value: Vec<u32>,
    /// Whether the DFA has a Teddy SIMD prefilter. When true, Teddy can skip
    /// non-matching regions — the custom `next_state` loop cannot replicate
    /// this, so materialized text paths use `try_find_overlapping` instead.
    has_prefilter: bool,
}

#[cfg(feature = "dfa")]
impl BytewiseDFAEngine {
    fn is_match(&self, text: &str) -> bool {
        self.dfa
            .try_find(&Input::new(text))
            .is_ok_and(|m| m.is_some())
    }

    /// Prefilter-aware overlapping scan over materialized text.
    ///
    /// With Teddy prefilter: drives `try_find_overlapping` (Teddy skips
    /// non-matching regions). Without: custom `next_state` loop.
    #[inline(always)]
    fn for_each_match_value(
        &self,
        text: &str,
        mut on_value: impl FnMut(u32, usize, usize) -> bool,
    ) -> bool {
        if self.has_prefilter {
            let input = Input::new(text);
            let mut state = OverlappingState::start();
            loop {
                if self.dfa.try_find_overlapping(&input, &mut state).is_err() {
                    break;
                }
                match state.get_match() {
                    None => break,
                    Some(m) => {
                        let pid = m.pattern().as_usize();
                        // SAFETY: `pid` is a pattern id from the DFA; bounded
                        // by construction.
                        unsafe { core::hint::assert_unchecked(pid < self.dfa_to_value.len()) };
                        let value = self.dfa_to_value[pid];
                        if on_value(value, m.start(), m.end()) {
                            return true;
                        }
                    }
                }
            }
            false
        } else {
            // No prefilter: is_special fires only for dead/match states (never
            // start states), so the loop is both correct and branch-minimal.
            self.scan(text.as_bytes(), on_value)
        }
    }

    /// Custom `next_state` scan from a streaming byte iterator.
    #[cfg_attr(feature = "_profile_boundaries", inline(never))]
    #[cfg_attr(not(feature = "_profile_boundaries"), inline(always))]
    fn scan_from_iter(
        &self,
        iter: impl Iterator<Item = u8>,
        mut on_value: impl FnMut(u32, usize, usize) -> bool,
    ) -> bool {
        let anchored = Anchored::No;
        let mut sid = match self.dfa.start_state(anchored) {
            Ok(s) => s,
            Err(_) => return false,
        };
        for (pos, byte) in iter.enumerate() {
            sid = self.dfa.next_state(anchored, sid, byte);
            if self.dfa.is_special(sid) {
                if self.dfa.is_dead(sid) {
                    break;
                }
                if self.dfa.is_match(sid) {
                    let end = pos + 1;
                    for i in 0..self.dfa.match_len(sid) {
                        let pid = self.dfa.match_pattern(sid, i);
                        let start = end - self.dfa.pattern_len(pid);
                        // SAFETY: pid is a DFA pattern id; bounded by
                        // construction.
                        let value = unsafe { *self.dfa_to_value.get_unchecked(pid.as_usize()) };
                        if on_value(value, start, end) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    fn heap_bytes(&self) -> usize {
        self.dfa.memory_usage() + self.dfa_to_value.capacity() * size_of::<u32>()
    }

    /// Custom `next_state` scan over materialized bytes.
    ///
    /// In the DFA, match states encode all overlapping hits (failure-link
    /// matches baked in during construction), so `0..match_len(sid)` yields
    /// the complete overlapping set.
    #[cfg_attr(feature = "_profile_boundaries", inline(never))]
    #[cfg_attr(not(feature = "_profile_boundaries"), inline(always))]
    fn scan(&self, text: &[u8], mut on_value: impl FnMut(u32, usize, usize) -> bool) -> bool {
        let anchored = Anchored::No;
        let mut sid = match self.dfa.start_state(anchored) {
            Ok(s) => s,
            Err(_) => return false,
        };
        for (pos, &byte) in text.iter().enumerate() {
            sid = self.dfa.next_state(anchored, sid, byte);
            if self.dfa.is_special(sid) {
                if self.dfa.is_dead(sid) {
                    break;
                }
                if self.dfa.is_match(sid) {
                    let end = pos + 1;
                    for i in 0..self.dfa.match_len(sid) {
                        let pid = self.dfa.match_pattern(sid, i);
                        let start = end - self.dfa.pattern_len(pid);
                        // SAFETY: pid is a DFA pattern id; bounded by
                        // construction.
                        let value = unsafe { *self.dfa_to_value.get_unchecked(pid.as_usize()) };
                        if on_value(value, start, end) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
}

// ── Bytewise engine ─────────────────────────────────────────────────────

/// Bytewise scan engine.
///
/// The default build uses the DFA for both materialized and streaming paths.
/// Without the `dfa` feature, DAAC is the bytewise engine for both paths.
#[derive(Clone)]
struct BytewiseMatcher {
    #[cfg(feature = "dfa")]
    dfa_engine: BytewiseDFAEngine,
    #[cfg(not(feature = "dfa"))]
    daac: BytewiseDAACEngine<u32>,
}

impl ScanEngine for BytewiseMatcher {
    #[inline(always)]
    fn is_match(&self, text: &str) -> bool {
        #[cfg(feature = "dfa")]
        {
            self.dfa_engine.is_match(text)
        }
        #[cfg(not(feature = "dfa"))]
        {
            self.daac.find_iter(text).next().is_some()
        }
    }

    #[inline(always)]
    fn for_each_match_value(
        &self,
        text: &str,
        on_value: impl FnMut(u32, usize, usize) -> bool,
    ) -> bool {
        #[cfg(feature = "dfa")]
        {
            self.dfa_engine.for_each_match_value(text, on_value)
        }
        #[cfg(not(feature = "dfa"))]
        {
            let mut on_value = on_value;
            for hit in self.daac.find_overlapping_iter(text) {
                if on_value(hit.value(), hit.start(), hit.end()) {
                    return true;
                }
            }
            false
        }
    }

    #[inline(always)]
    fn for_each_match_value_from_iter(
        &self,
        iter: impl Iterator<Item = u8>,
        on_value: impl FnMut(u32, usize, usize) -> bool,
    ) -> bool {
        #[cfg(feature = "dfa")]
        {
            self.dfa_engine.scan_from_iter(iter, on_value)
        }
        #[cfg(not(feature = "dfa"))]
        {
            let mut on_value = on_value;
            for hit in self.daac.find_overlapping_iter_from_iter(iter) {
                if on_value(hit.value(), hit.start(), hit.end()) {
                    return true;
                }
            }
            false
        }
    }

    fn heap_bytes(&self) -> usize {
        #[cfg(feature = "dfa")]
        {
            self.dfa_engine.heap_bytes()
        }
        #[cfg(not(feature = "dfa"))]
        {
            self.daac.heap_bytes()
        }
    }
}

// ── Charwise engine ─────────────────────────────────────────────────────

type CharwiseMatcher = CharwiseDAACEngine<u32>;

impl ScanEngine for CharwiseMatcher {
    fn is_match(&self, text: &str) -> bool {
        self.find_iter(text).next().is_some()
    }

    #[inline(always)]
    fn for_each_match_value(
        &self,
        text: &str,
        mut on_value: impl FnMut(u32, usize, usize) -> bool,
    ) -> bool {
        for hit in self.find_overlapping_iter(text) {
            if on_value(hit.value(), hit.start(), hit.end()) {
                return true;
            }
        }
        false
    }

    #[inline(always)]
    fn for_each_match_value_from_iter(
        &self,
        iter: impl Iterator<Item = u8>,
        mut on_value: impl FnMut(u32, usize, usize) -> bool,
    ) -> bool {
        // SAFETY: The streaming iterators (DeleteFilterIterator,
        // NormalizeFilterIterator) yield valid UTF-8: delete outputs a
        // subsequence of complete codepoints; normalize outputs unmapped
        // codepoints verbatim plus valid UTF-8 replacement strings.
        for hit in unsafe { self.find_overlapping_iter_from_iter(iter) } {
            if on_value(hit.value(), hit.start(), hit.end()) {
                return true;
            }
        }
        false
    }

    fn heap_bytes(&self) -> usize {
        CharwiseDAACEngine::heap_bytes(self)
    }
}

// ── Engines bundle ──────────────────────────────────────────────────────

/// Both compiled scan engines. Always built together from the full pattern set.
#[derive(Clone)]
struct Engines {
    bytewise: BytewiseMatcher,
    charwise: CharwiseMatcher,
}

/// Dispatches to the bytewise or charwise engine based on character density.
///
/// Expands to: `if density >= threshold { bytewise.$method } else {
/// charwise.$method }`. Higher density = more ASCII-like = bytewise.
/// Avoids `dyn ScanEngine` (methods have `impl Trait` params → not
/// object-safe).
macro_rules! dispatch {
    ($engines:expr, $density:expr, $method:ident ($($arg:expr),*)) => {
        if $density >= CHARWISE_DENSITY_THRESHOLD {
            ScanEngine::$method(&$engines.bytewise, $($arg),*)
        } else {
            ScanEngine::$method(&$engines.charwise, $($arg),*)
        }
    };
}

// ── ScanPlan ────────────────────────────────────────────────────────────

/// Compiled scan engines together with the pattern metadata they report into.
///
/// Immutable after construction. Shared across all threads via `Arc` or by
/// virtue of [`SimpleMatcher`](super::SimpleMatcher) being `Send + Sync`.
///
/// Both engines are always built from the full pattern set. The charwise
/// engine gives ~1.6–1.9× throughput over bytewise on CJK-heavy text (3 UTF-8
/// bytes → 1 charwise transition). Engine selection is density-based at
/// runtime: bytewise for ≥ [`CHARWISE_DENSITY_THRESHOLD`], charwise below.
#[derive(Clone)]
pub(super) struct ScanPlan {
    engines: Engines,
    /// Flat index mapping automaton raw values back to rule-entry metadata.
    patterns: PatternIndex,
}

impl ScanPlan {
    /// Compiles the bytewise and charwise scan engines for the deduplicated
    /// pattern set.
    ///
    /// # Panics
    ///
    /// Panics if `dedup_patterns` is empty. The caller must reject empty
    /// pattern sets before calling this function.
    pub(super) fn compile(
        dedup_patterns: &[Cow<'_, str>],
        dedup_entries: Vec<Vec<PatternEntry>>,
        rule_info: &[RuleInfo],
    ) -> Result<Self, MatcherError> {
        debug_assert!(
            !dedup_patterns.is_empty(),
            "ScanPlan::compile called with zero patterns"
        );

        let patterns = PatternIndex::new(dedup_entries);
        let value_map = patterns.build_value_map(rule_info);
        let engines = compile_automata(dedup_patterns, &value_map)?;

        Ok(Self { engines, patterns })
    }

    /// Returns the pattern metadata referenced by the compiled scan engines.
    pub(super) fn patterns(&self) -> &PatternIndex {
        &self.patterns
    }

    /// Returns the estimated heap memory in bytes owned by all scan engines.
    pub(super) fn heap_bytes(&self) -> usize {
        self.engines.bytewise.heap_bytes()
            + self.engines.charwise.heap_bytes()
            + self.patterns.heap_bytes()
    }

    /// Returns whether any compiled pattern matches `text`.
    ///
    /// Density-based engine dispatch: bytewise for high character density
    /// (≥ [`CHARWISE_DENSITY_THRESHOLD`]), charwise below.
    /// Skips TLS state entirely — used as a fast path for
    /// `SimpleMatcher::is_match` when no text transforms are needed.
    #[inline(always)]
    pub(super) fn is_match(&self, text: &str) -> bool {
        let density = text_char_density(text);
        dispatch!(self.engines, density, is_match(text))
    }

    /// Calls `on_value` for each raw match value produced by the chosen engine.
    ///
    /// Returns `true` if the callback requests early exit. Engine selection is
    /// density-based: bytewise for high character density
    /// (≥ [`CHARWISE_DENSITY_THRESHOLD`]), charwise below.
    #[inline(always)]
    pub(super) fn for_each_match_value(
        &self,
        text: &str,
        density: f32,
        on_value: impl FnMut(u32, usize, usize) -> bool,
    ) -> bool {
        dispatch!(self.engines, density, for_each_match_value(text, on_value))
    }

    /// Returns whether the bytewise DFA has a Teddy SIMD prefilter active.
    ///
    /// When true, `find_overlapping_iter` on materialized text uses Teddy to
    /// skip non-matching regions — the fused streaming path cannot replicate
    /// this and should fall back to materialization.
    pub(super) fn has_dfa_prefilter(&self) -> bool {
        #[cfg(feature = "dfa")]
        {
            self.engines.bytewise.dfa_engine.has_prefilter
        }
        #[cfg(not(feature = "dfa"))]
        {
            false
        }
    }

    /// Calls `on_value` for each raw match value from a streaming byte
    /// iterator.
    ///
    /// Used by the fused transform-scan path. With `dfa`, bytewise scans use
    /// the DFA's low-level `next_state` loop. Without it, bytewise scans use
    /// DAAC; charwise scans always use charwise DAAC.
    #[inline(always)]
    pub(super) fn for_each_match_value_from_iter(
        &self,
        iter: impl Iterator<Item = u8>,
        density: f32,
        on_value: impl FnMut(u32, usize, usize) -> bool,
    ) -> bool {
        dispatch!(
            self.engines,
            density,
            for_each_match_value_from_iter(iter, on_value)
        )
    }
}

// ── Automaton compilation ───────────────────────────────────────────────

/// Compiles the bytewise and charwise automata from the deduplicated pattern
/// list.
///
/// Both engines are built from the FULL pattern set. Bytewise handles any
/// UTF-8 text via byte-level matching; charwise gives 1.6–1.9× throughput
/// on CJK text via character-granularity transitions.
///
/// # Panics
///
/// Panics if the bytewise automaton build thread panics internally. This should
/// not occur under normal operation — it indicates a bug in the underlying
/// `daachorse` or `aho-corasick` builder.
///
/// # Errors
///
/// Returns [`MatcherError`] if the `daachorse` or `aho-corasick` automaton
/// builders encounter an internal error during construction.
#[optimize(speed)]
fn compile_automata(
    dedup_patterns: &[Cow<'_, str>],
    value_map: &[u32],
) -> Result<Engines, MatcherError> {
    let all_patvals: Vec<(&str, u32)> = dedup_patterns
        .iter()
        .enumerate()
        .map(|(i, p)| (p.as_ref(), value_map[i]))
        .collect();

    std::thread::scope(|s| {
        let bytewise_handle = s.spawn(|| build_current_bytewise(all_patvals));
        let charwise = CharwiseDAACBuilder::new()
            .match_kind(DAACMatchKind::Standard)
            .build_with_values(
                dedup_patterns
                    .iter()
                    .enumerate()
                    .map(|(i, p)| (p.as_ref(), value_map[i])),
            )
            .map_err(MatcherError::automaton_build)?;
        let bytewise = bytewise_handle
            .join()
            .expect("bytewise automaton build panicked")?;
        Ok(Engines { bytewise, charwise })
    })
}

/// Builds the bytewise engine from the full pattern set.
fn build_current_bytewise(all_patvals: Vec<(&str, u32)>) -> Result<BytewiseMatcher, MatcherError> {
    #[cfg(feature = "dfa")]
    {
        let use_prefilter = all_patvals.len() <= TEDDY_PREFILTER_MAX_PATTERNS;
        let dfa_to_value: Vec<u32> = all_patvals.iter().map(|&(_, v)| v).collect();
        let dfa = AcDfaBuilder::new()
            .match_kind(AcMatchKind::Standard)
            .prefilter(use_prefilter)
            .build(all_patvals.iter().map(|(p, _)| p))
            .map_err(MatcherError::automaton_build)?;

        Ok(BytewiseMatcher {
            dfa_engine: BytewiseDFAEngine {
                has_prefilter: dfa.prefilter().is_some(),
                dfa,
                dfa_to_value,
            },
        })
    }
    #[cfg(not(feature = "dfa"))]
    {
        let daac = BytewiseDAACBuilder::new()
            .match_kind(DAACMatchKind::Standard)
            .build_with_values(all_patvals)
            .map_err(MatcherError::automaton_build)?;

        Ok(BytewiseMatcher { daac })
    }
}

// ── Production-equivalent characterization facade ─────────────────────

/// Engine variants available to the internal characterization harness.
#[cfg(feature = "_engine_characterization")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterizationEngineKind {
    /// Production bytewise DFA engine.
    AcDfa,
    /// Standalone bytewise DAAC with the v5 default SOG policy.
    DaacBytewise,
    /// Standalone bytewise DAAC with SOG disabled.
    DaacBytewiseNoPrefilter,
    /// Production charwise DAAC with the v5 default SOG policy.
    DaacCharwise,
    /// Charwise DAAC with SOG disabled.
    DaacCharwiseNoPrefilter,
}

#[cfg(feature = "_engine_characterization")]
impl CharacterizationEngineKind {
    /// Stable CSV/environment name used by the characterization harness.
    pub const fn name(self) -> &'static str {
        match self {
            Self::AcDfa => "ac_dfa",
            Self::DaacBytewise => "daac_bytewise",
            Self::DaacBytewiseNoPrefilter => "daac_bytewise_no_prefilter",
            Self::DaacCharwise => "daac_charwise",
            Self::DaacCharwiseNoPrefilter => "daac_charwise_no_prefilter",
        }
    }

    /// Parses the stable CSV/environment name.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "ac_dfa" => Some(Self::AcDfa),
            "daac_bytewise" => Some(Self::DaacBytewise),
            "daac_bytewise_no_prefilter" => Some(Self::DaacBytewiseNoPrefilter),
            "daac_charwise" => Some(Self::DaacCharwise),
            "daac_charwise_no_prefilter" => Some(Self::DaacCharwiseNoPrefilter),
            _ => None,
        }
    }
}

/// A production scan engine exposed only to the internal characterization
/// harness.
#[cfg(feature = "_engine_characterization")]
#[expect(
    clippy::large_enum_variant,
    reason = "Keep production engines inline so characterization adds no heap indirection."
)]
enum CharacterizationEngineInner {
    AcDfa(BytewiseMatcher),
    DaacBytewise(BytewiseDAACEngine<u32>),
    DaacCharwise(CharwiseDAACEngine<u32>),
}

/// A production scan engine exposed only to the internal characterization
/// harness.
#[cfg(feature = "_engine_characterization")]
pub struct CharacterizationEngine(CharacterizationEngineInner);

#[cfg(feature = "_engine_characterization")]
impl CharacterizationEngine {
    /// Builds one engine with the same builders and match semantics used by
    /// `ScanPlan`.
    pub fn build(kind: CharacterizationEngineKind, patterns: &[String]) -> Result<Self, String> {
        let patvals: Vec<(&str, u32)> = patterns
            .iter()
            .enumerate()
            .map(|(i, pattern)| (pattern.as_str(), i as u32))
            .collect();

        match kind {
            CharacterizationEngineKind::AcDfa => build_current_bytewise(patvals)
                .map(CharacterizationEngineInner::AcDfa)
                .map(Self)
                .map_err(|err| err.to_string()),
            CharacterizationEngineKind::DaacBytewise => BytewiseDAACBuilder::new()
                .match_kind(DAACMatchKind::Standard)
                .build_with_values(patvals)
                .map(CharacterizationEngineInner::DaacBytewise)
                .map(Self)
                .map_err(|err| err.to_string()),
            CharacterizationEngineKind::DaacBytewiseNoPrefilter => BytewiseDAACBuilder::new()
                .match_kind(DAACMatchKind::Standard)
                .use_prefilter(false)
                .build_with_values(patvals)
                .map(CharacterizationEngineInner::DaacBytewise)
                .map(Self)
                .map_err(|err| err.to_string()),
            CharacterizationEngineKind::DaacCharwise => CharwiseDAACBuilder::new()
                .match_kind(DAACMatchKind::Standard)
                .build_with_values(patvals)
                .map(CharacterizationEngineInner::DaacCharwise)
                .map(Self)
                .map_err(|err| err.to_string()),
            CharacterizationEngineKind::DaacCharwiseNoPrefilter => CharwiseDAACBuilder::new()
                .match_kind(DAACMatchKind::Standard)
                .use_prefilter(false)
                .build_with_values(patvals)
                .map(CharacterizationEngineInner::DaacCharwise)
                .map(Self)
                .map_err(|err| err.to_string()),
        }
    }

    /// Counts overlapping matches through the production materialized path.
    pub fn count_materialized(&self, text: &str) -> usize {
        let mut count = 0;
        let mut on_value = |_, _, _| {
            count += 1;
            false
        };
        match &self.0 {
            CharacterizationEngineInner::AcDfa(engine) => {
                ScanEngine::for_each_match_value(engine, text, &mut on_value);
            }
            CharacterizationEngineInner::DaacBytewise(engine) => {
                for hit in engine.find_overlapping_iter(text) {
                    let _ = hit;
                    count += 1;
                }
            }
            CharacterizationEngineInner::DaacCharwise(engine) => {
                ScanEngine::for_each_match_value(engine, text, &mut on_value);
            }
        }
        count
    }

    /// Counts overlapping matches through the production streaming path.
    pub fn count_streaming(&self, text: &str) -> usize {
        let mut count = 0;
        let mut on_value = |_, _, _| {
            count += 1;
            false
        };
        match &self.0 {
            CharacterizationEngineInner::AcDfa(engine) => {
                ScanEngine::for_each_match_value_from_iter(engine, text.bytes(), &mut on_value);
            }
            CharacterizationEngineInner::DaacBytewise(engine) => {
                for hit in engine.find_overlapping_iter_from_iter(text.bytes()) {
                    let _ = hit;
                    count += 1;
                }
            }
            CharacterizationEngineInner::DaacCharwise(engine) => {
                // SAFETY: `str::bytes()` yields a complete, valid UTF-8 stream.
                for hit in unsafe { engine.find_overlapping_iter_from_iter(text.bytes()) } {
                    let _ = hit;
                    count += 1;
                }
            }
        }
        count
    }

    /// Returns whether the engine reports any match through the same
    /// materialized fast path used by `ScanPlan::is_match`.
    pub fn is_match(&self, text: &str) -> bool {
        match &self.0 {
            CharacterizationEngineInner::AcDfa(engine) => ScanEngine::is_match(engine, text),
            CharacterizationEngineInner::DaacBytewise(engine) => {
                engine.find_iter(text).next().is_some()
            }
            CharacterizationEngineInner::DaacCharwise(engine) => ScanEngine::is_match(engine, text),
        }
    }

    /// Returns the engine-owned heap bytes reported by the upstream engines.
    pub fn heap_bytes(&self) -> usize {
        match &self.0 {
            CharacterizationEngineInner::AcDfa(engine) => ScanEngine::heap_bytes(engine),
            CharacterizationEngineInner::DaacBytewise(engine) => engine.heap_bytes(),
            CharacterizationEngineInner::DaacCharwise(engine) => engine.heap_bytes(),
        }
    }

    /// Returns whether the production DFA built a Teddy prefilter.
    pub fn has_dfa_prefilter(&self) -> bool {
        match &self.0 {
            CharacterizationEngineInner::AcDfa(engine) => engine.dfa_engine.has_prefilter,
            CharacterizationEngineInner::DaacBytewise(_)
            | CharacterizationEngineInner::DaacCharwise(_) => false,
        }
    }
}

#[cfg(all(test, feature = "dfa"))]
mod tests {
    use super::*;

    #[test]
    fn bytewise_dfa_streams_even_with_teddy_prefilter() {
        let patterns = vec![
            ("matcherbenchmarkneedle", 0),
            ("performancebenchmarkneedle", 1),
            ("streamingbenchmarkneedle", 2),
        ];
        let matcher = build_current_bytewise(patterns).unwrap();
        assert!(matcher.dfa_engine.has_prefilter);

        let mut hits = Vec::new();
        ScanEngine::for_each_match_value_from_iter(
            &matcher,
            b"xstreamingbenchmarkneedley".iter().copied(),
            |value, start, end| {
                hits.push((value, start, end));
                false
            },
        );
        assert_eq!(hits, vec![(2, 1, 25)]);
    }

    #[test]
    fn bytewise_dfa_skips_teddy_for_large_pattern_sets() {
        let patterns: Vec<String> = (0..=TEDDY_PREFILTER_MAX_PATTERNS)
            .map(|index| format!("matcherbenchmarkneedle{index:03}"))
            .collect();
        let pattern_values: Vec<(&str, u32)> = patterns
            .iter()
            .enumerate()
            .map(|(index, pattern)| (pattern.as_str(), index as u32))
            .collect();

        let matcher = build_current_bytewise(pattern_values).unwrap();
        assert!(!matcher.dfa_engine.has_prefilter);
    }
}
