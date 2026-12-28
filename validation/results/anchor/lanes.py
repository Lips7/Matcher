from pathlib import Path
p=Path('matcher_rs/src/search/lanes.rs')
s=p.read_text().replace('''        if !early && let Some(blocks) = self.blocks(text, true) {
            return blocks.visit_ids(hit);
        }''','''        if let Some(blocks) = self.blocks(text, true) {
            if !early {
                return blocks.visit_ids(hit);
            }
            if blocks.bytes.len() >= MIN_LANE_BYTES {
                let (stride, width) = layout::<LANES>(blocks.bytes.len(), blocks.overlap);
                return scan_lanes::<LANES, _, _>(blocks.dfa, blocks.bytes, blocks.overlap, |states, step| {
                    for (lane,&state) in states.iter().enumerate() {
                        if blocks.dfa.is_match(state) && (lane == 0 || step >= width - stride) {
                            for id in blocks.dfa.outputs(state) {
                                hit(id)?;
                            }
                        }
                    }
                    ControlFlow::Continue(())
                });
            }
        }''')
p.write_text(s)
