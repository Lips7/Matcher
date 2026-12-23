use super::Compiled;
use super::{EvaluationPlan, ExistencePlan, InputPlan};
use serde::Serialize;

#[derive(Serialize)]
pub struct Plan {
    pub rules: usize,
    pub heap_bytes: usize,
    pub evaluation: &'static str,
    pub existence: &'static str,
    pub input: &'static str,
    pub groups: Vec<GroupInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remainder: Option<Box<Plan>>,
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
pub(crate) fn plan(compiled: &Compiled) -> Plan {
    let mut evaluation = match compiled.evaluation_plan {
        EvaluationPlan::Literals => "literals",
        EvaluationPlan::IndependentLiterals => "independent-literals",
        EvaluationPlan::Direct => "direct",
        EvaluationPlan::Masked {
            positions: Some(_), ..
        } => "masked-anchored",
        EvaluationPlan::Masked { .. } => "masked",
        EvaluationPlan::Anchored(_) => "anchored",
        EvaluationPlan::SingleVeto(_) => "single-veto",
        EvaluationPlan::General => "general",
    };
    let existence = match compiled.existence_plan {
        ExistencePlan::General => "general",
        ExistencePlan::OriginalLiteral => "original",
        ExistencePlan::Views => "views",
        ExistencePlan::StreamPair => "stream-pair",
        ExistencePlan::SharedViews => "shared-views",
    };
    let input = match compiled.input {
        InputPlan::Separate => "separate",
        InputPlan::Filter(_) => "filter",
        InputPlan::Identity(_) => "identity",
    };
    let mut groups: Vec<_> = compiled
        .groups
        .iter()
        .map(|g| GroupInfo {
            strategy: match g.plan {
                super::GroupPlan::Stream => "stream-dfa",
                super::GroupPlan::Shift(_) => "shift-and",
                super::GroupPlan::Literals(Some(_)) => "romanized-tokens",
                super::GroupPlan::Literals(None) => "literals",
                super::GroupPlan::SingleLiteral(Some(_)) => "romanized-token",
                super::GroupPlan::SingleLiteral(None) => "single-literal",
                super::GroupPlan::Local {
                    masks: Some(_),
                    anchors: Some(_),
                } => "masked-anchored",
                super::GroupPlan::Local { masks: Some(_), .. } => "masked",
                super::GroupPlan::Local { .. } => "anchored",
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
    let mut remainder = None;
    if let Some(rules) = compiled.plain_rules() {
        if let Some(extra) = &rules.remainder {
            evaluation = match (rules.derived.is_empty(), rules.covered) {
                (true, true) => "packed-covered",
                (true, false) => "packed-mixed",
                (false, true) => "packed-derived-covered",
                (false, false) => "packed-derived-mixed",
            };
            remainder = Some(Box::new(plan(extra)));
        } else if !rules.derived.is_empty() {
            evaluation = "packed-derived";
        }
        groups.push(GroupInfo {
            strategy: "packed",
            scanner: match &rules.scan {
                super::PlainIndex::Split(_) => "split",
                super::PlainIndex::Prefix(_) => "prefix",
                super::PlainIndex::Search { index, .. } => index.scanner(),
            },
            transform: 0,
            ascii_folded: false,
            segments: 0,
            subscribers: 0,
        });
    }
    let identity_scanner = match &compiled.input {
        InputPlan::Identity(pair) => Some(pair.1.index.scanner()),
        _ => None,
    };
    Plan {
        rules: compiled.rule_count(),
        heap_bytes: compiled.heap_bytes(),
        evaluation,
        existence,
        input,
        groups,
        remainder,
        identity_scanner,
    }
}
