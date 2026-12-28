from pathlib import Path
def change(file,*rules):
    p=Path(file)
    s=p.read_text()
    for a,b in rules:
        assert a in s,a
        s=s.replace(a,b)
    p.write_text(s)
change('matcher_rs/src/search/window.rs',
('''        if let Some(pairs) = &self.pairs
            && self.use_vector(pairs.backend, bytes)''','''        // Witnesses have already tried the vector path in any().
        if !witness
            && let Some(pairs) = &self.pairs
            && self.use_vector(pairs.backend, bytes)'''),
('''            // A witness can switch to parallel DFA lanes as soon as
            // candidates cluster. Ordered queries allow more slack.
            let slack = if witness { 2 } else { 8 } * STEP;''','''            let slack = 8 * STEP;'''),
('''    // Charge each candidate at least one check and each bucket entry
    // one more if needed. On a burst, leave the unverified anchor and
    // all possible starts that contain it for the fallback scanner.''','''    // Charge each bucket entry one check and each empty bucket one
    // lookup. On a burst, leave the unverified anchor and all possible
    // starts containing it for the fallback scanner.'''),
('''            && bytes.len() >= 64 + 3''','''            && self.use_vector(pairs.backend, bytes)'''),
('''                    // Full vectors cover every four-byte anchor, including
                    // the last one. Only the final triple is outstanding.''','''                    // The vector scan covers every four-byte anchor.
                    // Only the final triple is outstanding.'''))
change('matcher_rs/src/query/literals/plain.rs',
('''    pub(super) fn window_first(
        &self,
        text: &str,
        goal: WindowGoal,
    ) -> Result<Option<crate::search::Hit>, usize> {
        self.windows(text, goal).ok_or(0usize)?.first(
            self.patterns(),
            text,
            matches!(goal, WindowGoal::Any),
        )
    }''','''    pub(super) fn window_first(&self, text: &str) -> Result<Option<crate::search::Hit>, usize> {
        self.windows(text, WindowGoal::First).ok_or(0usize)?.first(self.patterns(),text,false)
    }'''))
change('matcher_rs/src/query/literals/first.rs',
('compiler::{Compiled, Group, PlainIndex, WindowGoal}','compiler::{Compiled, Group, PlainIndex}'),
('.window_first(text, WindowGoal::First)','.window_first(text)'))
change('matcher_rs/tests/unit/search/simd.rs',('[[255; 64]; 5]','[[255; 64]; 6]'))
