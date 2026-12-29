from pathlib import Path
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text()
s=s[:s.index('// Exhaustive groups use a dense')] + '''// Keep just the columns with a possible hit. In the densest case the
// step number plus six states still fits in the old 16 KiB hit budget.
const COLUMNS: usize = 624;
const LOG_STATES: usize = LANES * COLUMNS - (LANES - 1) * (MAX_OVERLAP_PATTERN + LANES - 2);

struct Columns {
    steps: [MaybeUninit<u16>; COLUMNS],
    states: [[MaybeUninit<State>; COLUMNS]; LANES],
}

''' +s[s.index('#[inline]\nfn accepting_mask'):]
i=s.index('    fn log_states')
j=s.index('    #[inline(never)]\n    fn stream_ends',i)
s=s[:i]+'''    fn collect_columns(&self, bytes: &[u8], log: &mut Columns) -> usize {
        let mut len = 0;
        // scan_lanes computes one OR across all the lanes. A negative
        // answer costs no writes, including to the position stream.
        let _: ControlFlow<()> = scan_lanes::<LANES, _, _>(
            self.dfa, bytes, self.overlap, |states, step| {
                log.steps[len].write(step as u16);
                for (column, &state) in log.states.iter_mut().zip(states) {
                    column[len].write(state);
                }
                len += 1;
                ControlFlow::Continue(())
            },
        );
        len
    }

'''+s[j:]
s=s.replace('''        let mut storage = [MaybeUninit::uninit(); LOG_STATES];''','''        let mut log = Columns {
            steps: [MaybeUninit::uninit(); COLUMNS],
            states: [[MaybeUninit::uninit(); COLUMNS]; LANES],
        };''')
i=s.index('            let log = self.log_states')
j=s.index('            begin = end;',i)
s=s[:i]+'''            let bytes = &self.bytes[start..end];
            let count = self.collect_columns(bytes, &mut log);
            if count != 0 {
                let (stride, width) = layout::<LANES>(bytes.len(), self.overlap);
                for (lane, column) in log.states.iter().enumerate() {
                    // SAFETY: collect_columns fully initializes all six entries and the step
                    // before incrementing count. This block owns the log until the next scan.
                    let states = unsafe { std::slice::from_raw_parts(column.as_ptr().cast(), count) };
                    let skip = if lane == 0 { begin - start } else { width - stride };
                    for (j, chunk) in states.chunks(16).enumerate() {
                        let mut mask = accepting_mask(chunk, self.dfa.first_match);
                        while mask != 0 {
                            let pos = mask.trailing_zeros() as usize;
                            mask &= mask - 1;
                            // SAFETY: the mask contains only initialized positions.
                            let step = unsafe { log.steps[j * 16 + pos].assume_init() } as usize;
                            if step < skip {
                                continue;
                            }
                            let end = self.offset + start + lane * stride + step + 1;
                            for id in self.dfa.outputs(chunk[pos]) {
                                on_hit(id, end)?;
                            }
                        }
                    }
                }
            }
''' +s[j:]
p.write_text(s)
p=Path('matcher_rs/tests/unit/search/lanes.rs')
s=p.read_text()
i=s.index('fn complete_groups_log_the_last_owned_state')
a=s[:i]
s=s[i:].replace('use std::{mem::MaybeUninit, ops::ControlFlow};','use std::ops::ControlFlow;')
s=s.replace('        let mut states = Vec::new();\n','').replace('            states.push(state);\n','')
s=s[:s.index('        if bytes.len() <= LOG_STATES {')]+s[s.index('        for stop in [1, 2, expected.len()'):]
s=s.replace('    let data = format!', '''    for gap in [1, 6, 17, 63, 256, 4096] {
        let mut bytes = vec![b'_'; LOG_STATES * 3 + 47];
        for byte in bytes.iter_mut().step_by(gap) {
            *byte = b'a';
        }
        check(&bytes);
    }
    for length in 0..=LOG_STATES {
        for overlap in 0..super::MAX_OVERLAP_PATTERN {
            assert!(super::layout::<{super::LANES}>(length, overlap).1 <= super::COLUMNS);
        }
    }
    let data = format!''')
p.write_text(a+s)
