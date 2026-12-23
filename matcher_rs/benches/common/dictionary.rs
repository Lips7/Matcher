use matcher_rs::{Matcher, RuleKind, Transform};
use std::collections::HashSet;

#[derive(Clone, Copy)]
pub struct Dictionary<'a> {
    pub kind: RuleKind,
    pub rules: &'a [(Transform, u32, String)],
}

impl Dictionary<'_> {
    #[inline(never)]
    pub fn build(self) -> Matcher {
        self.rules
            .iter()
            .fold(Matcher::builder(), |b, (t, id, text)| match self.kind {
                RuleKind::Expression => b.add_expression(*id, *t, text),
                RuleKind::Literal => b.add_literal(*id, *t, text),
                kind => panic!("unsupported fixture rule kind {kind:?}"),
            })
            .build()
            .expect("valid fixture")
    }

    pub fn verify(self, matcher: &Matcher) -> u64 {
        let mut digest = 0xcbf29ce484222325;
        super::proof::hash(&mut digest, &(self.rules.len() as u64).to_le_bytes());
        let mut ids = HashSet::with_capacity(self.rules.len());
        for (t, id, text) in self.rules {
            assert!(ids.insert(*id), "duplicate fixture ID {id}");
            let rule = matcher
                .rule(*id)
                .unwrap_or_else(|| panic!("missing fixture ID {id}"));
            assert_eq!(
                (rule.id, rule.kind, rule.transform, rule.text),
                (*id, self.kind, *t, text.as_str())
            );
            super::proof::hash_rule(&mut digest, rule);
        }
        digest
    }
}
