from pathlib import Path
base=Path("matcher_rs/src")
def replace(sub,a,b):
 p=base/sub
 t=p.read_text()
 assert a in t,a
 p.write_text(t.replace(a,b,1))
replace('compiler/plain.rs','''        match &self.scan {
            PlainIndex::Prefix(_) => None,
            PlainIndex::Small(f) => f.index.batch_dfa(),
            PlainIndex::Split(s) => s.joined.as_ref()?.batch_dfa(),
            PlainIndex::Search { index, .. } => index.batch_dfa(),
        }''','''        let mut batch = match &self.scan {
            PlainIndex::Prefix(_) => None,
            PlainIndex::Small(f) => f.index.batch_dfa(),
            PlainIndex::Split(s) => s.joined.as_ref()?.batch_dfa(),
            PlainIndex::Search { index, .. } => index.batch_dfa(),
        }?;
        batch.rules = Some(self);
        Some(batch)''')
replace('search/batch.rs',"""    dfa: &'a Dfa,""", """    pub(crate) rules: Option<&'a crate::compiler::PackedRules>,
    dfa: &'a Dfa,""")
replace('search/batch.rs',"""            dfa,
            skip_ascii""","""            rules: None,
            dfa,
            skip_ascii""")
replace("search/filter.rs","""    // Only complete SIMD""", """    pub(super) fn skip(&self, bytes: &[u8]) -> usize {
        match self.backend.scan(&self.tables, bytes, |at, _| ControlFlow::Break(at)) {
            ControlFlow::Continue(pos) | ControlFlow::Break(pos) => pos,
        }
    }

    // Only complete SIMD""")
replace("search/window.rs","""    // Only complete SIMD""", """    pub(super) fn skip(&self, bytes: &[u8]) -> usize {
        use std::ops::ControlFlow;
        let Some(p) = &self.pairs else { return 0 };
        match p.backend.scan(&p.tables, bytes, |at, _| ControlFlow::Break(at)) {
            ControlFlow::Continue(pos) | ControlFlow::Break(pos) => pos.saturating_sub(self.max_offset),
        }
    }

    // Only complete SIMD""")
replace("search/batch.rs","""    // The first matching state""","""    #[inline(never)]
    fn try_skip(&self, text: &str, left: &mut &[u8], cursor: &mut Cursor<'_, false>) {
        use crate::compiler::{PlainIndex, WindowGoal};
        let Some(rules) = self.rules else { return };
        let base = text.len().saturating_sub(left.len() + self.dfa.max_pattern_len() - 1);
        let bytes = &text.as_bytes()[base..];
        let scanned = bytes.len() - left.len();
        let skipped = match &rules.scan {
            PlainIndex::Small(f) => f.skip(bytes),
            _ => rules.windows(text, WindowGoal::First).map_or(0, |w| w.skip(bytes)),
        };
        if skipped > scanned {
            *left = &left[skipped - scanned..];
            cursor.reset();
        }
    }

    // The first matching state""")
replace("search/batch.rs","""                    if !ORDERED {
                        prepare_witnesses""","""                    if !ORDERED {
                        for i in 0..4 {
                            if bytes[i].len() >= 128 {
                                self.try_skip(texts[ids[i]], &mut bytes[i], &mut cursors[i]);
                            }
                        }
                        prepare_witnesses""")
