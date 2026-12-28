from pathlib import Path
import sys
root=Path('matcher_rs/src')
cap=int(sys.argv[1])
def change(path,edits):
 p=root/path
 s=p.read_text()
 for a,b in edits:
  assert a in s, a
  s=s.replace(a,b)
 p.write_text(s)
change('compiler/plain.rs',[
('    pub(crate) fn batch_dfa(&self)', '''    pub(crate) fn vectorized(&self) -> bool {
        matches!(self.scan, PlainIndex::Small(_)) || self.windows.as_ref().is_some_and(|w| w.vectorized())
    }

    pub(crate) fn batch_dfa(&self)'''),
('''(matches!(self.scan, PlainIndex::Small(_))
                || self.windows.as_ref().is_some_and(|w| w.vectorized()))''','self.vectorized()'),
('long && matches!(goal, WindowGoal::Any)', 'long && matches!(goal, WindowGoal::Any) && !windows.vectorized()')])
change('query/literals/plain.rs',[('    fn any_pattern(', '    pub(crate) fn any_pattern(')])
change('query/batch.rs',[
('let Some((_, batch)) = eligible::<0>', 'let Some((rules, batch)) = eligible::<0>'),
('    batch.first(texts, output, |_| true);','    batch.first(texts, output, |_| true, rules.vectorized().then_some(|s: &str|rules.any_pattern(s)));'),
('    batch.first(texts, output, |pattern| Some(rules.id(pattern)));','    batch.first(texts, output, |pattern| Some(rules.id(pattern)), rules.vectorized().then_some(|s: &str|rules.any_pattern(s)));')])
change('search/batch.rs',[
('pub(crate) fn first<T>(&self, texts: &[&str], output: &mut [T], result: impl Fn(usize) -> T) {\n        self.scan::<false>(texts, |_, id, dfa, state, _| {\n            output[id] = result(dfa.longest(state));\n            true\n        });',
'''pub(crate) fn first<T: Default + PartialEq>(&self, texts: &[&str], output: &mut [T], result: impl Fn(usize) -> T, finish: Option<impl Fn(&str) -> Option<usize>>) {
        const PREFIX: usize = PREFIXSIZE;
        let emit = |_: usize, id:usize, dfa:&Dfa, state:State, _:usize| {
            output[id] = result(dfa.longest(state));
            true
        };
        if let Some(finish) = finish {
            self.scan::<false, PREFIX>(texts, emit);
            let start = PREFIX.saturating_sub(self.dfa.max_pattern_len() - 1);
            for (text, value) in texts.iter().zip(output) {
                if text.len() > PREFIX && *value == T::default()
                    && let Some(pattern) = finish(&text[text.ceil_char_boundary(start)..])
                {
                    *value = result(pattern);
                }
            }
        } else {
            self.scan::<false, 0>(texts, emit);
        }'''.replace('PREFIXSIZE',str(cap))),
('self.scan::<true>', 'self.scan::<true, 0>'),
('fn scan<const ORDERED: bool>', 'fn scan<const ORDERED: bool, const CAP: usize>'),
('        let dfa = self.dfa;', '''        let dfa = self.dfa;
        let end = |row:usize| if CAP == 0 { texts[row].len() } else { texts[row].len().min(CAP) };'''),
('                let text = if self.skip_ascii {','''                if CAP != 0 {
                    return Some((id, &text.as_bytes()[..end(id)]));
                }
                let text = if self.skip_ascii {'''),
('if !ORDERED {\n                        prepare_witnesses','if !ORDERED && CAP == 0 {\n                        prepare_witnesses'),
('texts[ids[j]].len()', 'end(ids[j])'),('texts[ids[lane]].len()', 'end(ids[lane])'),
('let len = if ORDERED { len } else { len.min(PROBE) };','let len = if ORDERED || CAP != 0 || dfa.max_pattern_len() > PROBE / WINDOWS {len} else {len.min(PROBE)};'),
('if !ORDERED && pos == PROBE','if !ORDERED && CAP == 0 && pos == PROBE'),
('Warming both groups of four windows must cost no more\n            // than the probe already scanned, and at most 1/8 of a row.', 'Budget the overlap of both sets of four windows against the\n            // probe and 1/8 of a row before stride rounding.')])
change('../tests/unit/search/batch.rs', [('.scan::<true>','.scan::<true, 0>'),('.scan::<false>', '.scan::<false, 0>')])
