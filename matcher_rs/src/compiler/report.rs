use super::{EvaluationPlan, ExistencePlan, InputPlan};
use crate::Matcher;
use serde::Serialize;

#[derive(Serialize)]
pub struct Plan {
    pub rules: usize,
    pub heap_bytes: usize,
    pub evaluation: &'static str,
    pub existence: &'static str,
    pub input: &'static str,
    pub groups: Vec<GroupInfo>,
    pub identity_scanner: Option<&'static str>,
}

#[derive(Serialize)]
pub struct GroupInfo {
    pub strategy: &'static str,
    pub scanner: &'static str,
    pub transform: u16,
    pub ascii_folded: bool,
    pub segments: usize,
    pub subscribers: usize,
}

/// Describe compiled choices without formatting rule contents or index tables.
pub fn plan(matcher: &Matcher) -> Plan {
    let compiled = &matcher.compiled;
    let evaluation = match compiled.evaluation_plan {
        EvaluationPlan::Literals => "literals",
        EvaluationPlan::Direct => "direct",
        EvaluationPlan::Masked(_) => "masked",
        EvaluationPlan::Anchored(_) => "anchored",
        EvaluationPlan::SingleVeto(_) => "single-veto",
        EvaluationPlan::General => "general",
    };
    let existence = match compiled.existence_plan {
        ExistencePlan::General => "general",
        ExistencePlan::OriginalLiteral => "original",
        ExistencePlan::Views => "views",
        ExistencePlan::SharedViews => "shared-views",
    };
    let input = match compiled.input {
        InputPlan::Separate => "separate",
        InputPlan::Filter(_) => "filter",
        InputPlan::Identity(_) => "identity",
    };
    let groups = compiled
        .groups
        .iter()
        .map(|g| GroupInfo {
            strategy: match g.plan {
                super::GroupPlan::Packed => "packed",
                super::GroupPlan::Literals => "literals",
                super::GroupPlan::SingleLiteral => "single-literal",
                super::GroupPlan::Segments => "segments",
                super::GroupPlan::DirectMajority => "direct-majority",
            },
            scanner: g.index.scanner(),
            transform: g.pipeline.bits(),
            ascii_folded: g.ascii_folded,
            segments: g.segments.len(),
            subscribers: g.subscribers.len(),
        })
        .collect();
    let identity_scanner = match &compiled.input {
        InputPlan::Identity(pair) => Some(pair.1.index.scanner()),
        _ => None,
    };
    Plan {
        rules: compiled.rule_count(),
        heap_bytes: matcher.heap_bytes(),
        evaluation,
        existence,
        input,
        groups,
        identity_scanner,
    }
}
