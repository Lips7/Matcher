use super::Compiled;
use super::{EvaluationPlan, ExistencePlan, InputPlan};
use serde::Serialize;

/// A snapshot of compiler choices for one matcher or residual dictionary.
#[derive(Serialize)]
pub struct Plan {
    /// Number of accepted rule IDs in this dictionary.
    pub rules: usize,
    /// Estimated heap bytes retained by the compiled dictionary.
    pub heap_bytes: usize,
    /// Strategy for combining hits into satisfied rules.
    pub evaluation: &'static str,
    /// Strategy for queries that can stop at any satisfied rule.
    pub existence: &'static str,
    /// How the matcher selects input views before scanning.
    pub input: &'static str,
    /// Search groups in this plan, excluding those listed under the remainder.
    pub groups: Vec<GroupInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// Additional plan for rules outside the packed index, when present.
    pub remainder: Option<Box<Plan>>,
    /// Scanner used when the input can be searched without transformation.
    pub identity_scanner: Option<&'static str>,
}

/// How one group of rules shares a search index and an input view.
#[derive(Serialize)]
pub struct GroupInfo {
    /// How hits from this group are evaluated.
    pub strategy: &'static str,
    /// Search backend selected for the group.
    pub scanner: &'static str,
    /// Transformation mask for the input view, or zero for a packed group.
    pub transform: u16,
    /// Whether this group folds ASCII case in its scanner.
    pub ascii_folded: bool,
    /// Number of compiled segment records in the group.
    pub segments: usize,
    /// Number of dispatch entries mapping pattern hits to rule or segment slots.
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
