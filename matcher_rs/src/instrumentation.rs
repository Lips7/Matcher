//! Process-wide counters for the isolated diagnostic executable.
//! Reset only while all query workers are idle. Never use for timing.

use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

pub use crate::compiler::report::{GroupInfo, Plan};
pub use crate::query::clear_scratch;

pub fn plan(matcher: &crate::Matcher) -> Plan {
    crate::compiler::report::plan(&matcher.compiled)
}

macro_rules! counters {
    ($($key:ident),+ $(,)?) => {
        #[derive(Clone, Copy)]
        pub(crate) enum Event { $($key),+ }
        const EVENTS:&[(&str,Event)] = &[$((stringify!($key),Event::$key)),+];
        static TOTALS:[AtomicUsize;EVENTS.len()]=[const{AtomicUsize::new(0)};EVENTS.len()];
    }
}

counters! {
    FusedIdScans, LiteralQueries, GeneralQueries, MaskQueries, AnchorQueries, DeferredVetoQueries,
    DirectProbes, DirectHits, DirectBlockAttempts, DirectBlockFallbacks,
    IdentityGroups, FilterRejects, SharedFactSkips, SubscriberVisits,
    TransformBypasses, TransformStages, ChangedStages, FusedPasses, PrefixProbes,
    OverlapCalls, OverlapInputBytes, OverlapHits, VisitorStops, StopEndBytes,
    ExistenceCalls, FirstPatternCalls, EarliestCalls, ProbeInputBytes,
    ParallelCalls, SerialFallbacks, WorkerChunks,
    BlockCalls, BlockInputBytes, BlockFallbacks, BatchScans, BatchTransitions,
    AnchorNominations, AnchorChecks, AnchorAccepted, AnchorVetoes,
    CandidatePushes, VetoThresholds, MaskPositive, MaskVetoed, BitmapPromotions,
    ScratchStarts, ResultGrowths, ViewStarts, SegmentGrowths, PositiveGrowths,
    MaxResultSlots, MaxSegmentSlots, MaxPositiveSlots, MaxBitmapWords,
}

pub(crate) fn add(event: Event, value: usize) {
    TOTALS[event as usize].fetch_add(value, Relaxed);
}
pub(crate) fn peak(event: Event, value: usize) {
    TOTALS[event as usize].fetch_max(value, Relaxed);
}

/// Start an isolated pass after fixture construction and verification.
pub fn reset() {
    for value in &TOTALS {
        value.store(0, Relaxed);
    }
}
/// Read totals after the query and any parallel work have returned.
pub fn snapshot() -> BTreeMap<&'static str, usize> {
    EVENTS
        .iter()
        .map(|&(name, event)| (name, TOTALS[event as usize].load(Relaxed)))
        .collect()
}
